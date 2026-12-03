//! Single-stream atomic inbox/state/outbox reference model.
use crate::State;
use std::collections::BTreeMap;

const MAX_BYTES: usize = 65_536;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Command {
    pub operation: u128,
    pub expected_revision: u64,
    pub request: Vec<u8>,
    pub next_state: Vec<u8>,
    pub effect: Option<Vec<u8>>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    Invalid,
    Conflict,
    StaleRevision,
    Exhausted,
    Unknown,
    InvalidTransition,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Receipt {
    pub revision: u64,
    pub replay: bool,
}

struct Committed {
    command: Command,
    revision: u64,
    effect_state: Option<State>,
}

/// One logical stream. Caller must authenticate and scope access externally.
/// Neither process memory nor this API provides crash durability.
#[derive(Default)]
pub struct Journal {
    revision: u64,
    state: Vec<u8>,
    inbox: BTreeMap<u128, Committed>,
}

impl Journal {
    pub fn state(&self) -> (u64, &[u8]) {
        (self.revision, &self.state)
    }

    pub fn commit(&mut self, command: Command) -> Result<Receipt, Error> {
        if command.operation == 0
            || command.request.len() > MAX_BYTES
            || command.next_state.len() > MAX_BYTES
            || command.effect.as_ref().is_some_and(|b| b.len() > MAX_BYTES)
        {
            return Err(Error::Invalid);
        }
        if let Some(previous) = self.inbox.get(&command.operation) {
            return if previous.command == command {
                Ok(Receipt {
                    revision: previous.revision,
                    replay: true,
                })
            } else {
                Err(Error::Conflict)
            };
        }
        if command.expected_revision != self.revision {
            return Err(Error::StaleRevision);
        }
        let revision = self.revision.checked_add(1).ok_or(Error::Exhausted)?;
        let state = command.next_state.clone();
        let effect_state = command.effect.as_ref().map(|_| State::Pending);
        self.inbox.insert(
            command.operation,
            Committed {
                command,
                revision,
                effect_state,
            },
        );
        self.state = state;
        self.revision = revision;
        Ok(Receipt {
            revision,
            replay: false,
        })
    }

    pub fn effect(&self, operation: u128) -> Option<(State, &[u8])> {
        let record = self.inbox.get(&operation)?;
        Some((record.effect_state?, record.command.effect.as_deref()?))
    }

    /// Dispatch admission is deliberately non-idempotent: a second worker
    /// cannot interpret a repeated transition as permission to send.
    pub fn transition(&mut self, operation: u128, next: State) -> Result<(), Error> {
        let record = self.inbox.get_mut(&operation).ok_or(Error::Unknown)?;
        let current = record.effect_state.ok_or(Error::Unknown)?;
        if !current.can_transition_to(next) {
            return Err(Error::InvalidTransition);
        }
        record.effect_state = Some(next);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(operation: u128, expected_revision: u64, value: u8) -> Command {
        Command {
            operation,
            expected_revision,
            request: vec![value],
            next_state: vec![value],
            effect: Some(vec![value]),
        }
    }

    #[test]
    fn commit_replay_and_conflict_preserve_state_and_effect() {
        let mut journal = Journal::default();
        let c = command(1, 0, 9);
        assert_eq!(
            journal.commit(c.clone()),
            Ok(Receipt {
                revision: 1,
                replay: false,
            })
        );
        journal.commit(command(2, 1, 8)).unwrap();
        assert_eq!(
            journal.commit(c),
            Ok(Receipt {
                revision: 1,
                replay: true,
            })
        );
        assert_eq!(journal.commit(command(1, 0, 7)), Err(Error::Conflict));
        assert_eq!(journal.commit(command(3, 0, 7)), Err(Error::StaleRevision));
        assert_eq!(journal.state(), (2, &[8][..]));
        assert_eq!(journal.effect(1), Some((State::Pending, &[9][..])));
        assert_eq!(journal.effect(3), None);
    }

    #[test]
    fn uncertain_effect_is_never_admitted_for_dispatch_again() {
        let mut journal = Journal::default();
        let c = command(1, 0, 9);
        journal.commit(c.clone()).unwrap();
        journal.transition(1, State::Dispatching).unwrap();
        assert_eq!(
            journal.transition(1, State::Dispatching),
            Err(Error::InvalidTransition)
        );
        journal.transition(1, State::Uncertain).unwrap();
        assert!(journal.commit(c).unwrap().replay);
        assert_eq!(
            journal.transition(1, State::Dispatching),
            Err(Error::InvalidTransition)
        );
        journal.transition(1, State::Confirmed).unwrap();
        assert_eq!(
            journal.transition(1, State::Rejected),
            Err(Error::InvalidTransition)
        );
        assert_eq!(journal.effect(1), Some((State::Confirmed, &[9][..])));
    }

    #[test]
    fn invalid_and_no_effect_commands_cannot_create_dispatch_intents() {
        let mut journal = Journal::default();
        let mut c = command(1, 0, 9);
        c.effect = Some(vec![0; MAX_BYTES + 1]);
        assert_eq!(journal.commit(c), Err(Error::Invalid));
        assert_eq!(journal.state(), (0, &[][..]));
        let mut c = command(1, 0, 9);
        c.effect = None;
        journal.commit(c).unwrap();
        assert_eq!(
            journal.transition(1, State::Dispatching),
            Err(Error::Unknown)
        );
        assert_eq!(journal.effect(1), None);
    }
}
