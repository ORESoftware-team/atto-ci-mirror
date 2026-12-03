//! Sequential synthetic payment reference. No ledger, durable storage or authenticated receipts.
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Key {
    pub entity: u64,
    pub payment: u64,
    pub asset: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Context {
    pub key: Key,
    pub epoch: u64,
    pub revision: u64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
    Authorize(i128),
    Capture(i128),
    Release(i128),
    Settle(i128),
    Refund(i128),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Outcome {
    Admitted,
    Pending,
    Uncertain,
    Confirmed,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    Confirmed,
    DefinitivelyFailed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    InvalidIdentity,
    ForeignScope,
    StaleWriter,
    StaleRevision,
    Conflict,
    Busy,
    InvalidAmount,
    InvalidState,
    Overflow,
    UnknownEffect,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Amounts {
    pub authorized: i128,
    pub captured: i128,
    pub released: i128,
    pub settled: i128,
    pub refunded: i128,
}

impl Amounts {
    fn apply(mut self, command: Command) -> Result<Self, Error> {
        let amount = match command {
            Command::Authorize(a)
            | Command::Capture(a)
            | Command::Release(a)
            | Command::Settle(a)
            | Command::Refund(a) => a,
        };
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        match command {
            Command::Authorize(_) if self.authorized == 0 => self.authorized = amount,
            Command::Authorize(_) => return Err(Error::InvalidState),
            Command::Capture(_) => {
                let total = self.captured.checked_add(amount).ok_or(Error::Overflow)?;
                if total
                    > self
                        .authorized
                        .checked_sub(self.released)
                        .ok_or(Error::Overflow)?
                {
                    return Err(Error::InvalidAmount);
                }
                self.captured = total;
            }
            Command::Release(_) => {
                let total = self.released.checked_add(amount).ok_or(Error::Overflow)?;
                if total
                    > self
                        .authorized
                        .checked_sub(self.captured)
                        .ok_or(Error::Overflow)?
                {
                    return Err(Error::InvalidAmount);
                }
                self.released = total;
            }
            Command::Settle(_) => {
                let total = self.settled.checked_add(amount).ok_or(Error::Overflow)?;
                if total > self.captured {
                    return Err(Error::InvalidAmount);
                }
                self.settled = total;
            }
            Command::Refund(_) => {
                let total = self.refunded.checked_add(amount).ok_or(Error::Overflow)?;
                if total > self.settled {
                    return Err(Error::InvalidAmount);
                }
                self.refunded = total;
            }
        }
        Ok(self)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Effect {
    id: u128,
    command: Command,
    uncertain: bool,
}

pub struct Payment {
    key: Key,
    epoch: u64,
    revision: u64,
    amounts: Amounts,
    pending: Option<Effect>,
    completed: BTreeMap<u128, (Command, Decision)>,
}

impl Payment {
    pub fn new(key: Key) -> Result<Self, Error> {
        if key.entity == 0 || key.payment == 0 || key.asset == 0 {
            return Err(Error::InvalidIdentity);
        }
        Ok(Self {
            key,
            epoch: 1,
            revision: 0,
            amounts: Amounts::default(),
            pending: None,
            completed: BTreeMap::new(),
        })
    }

    pub const fn context(&self) -> Context {
        Context {
            key: self.key,
            epoch: self.epoch,
            revision: self.revision,
        }
    }

    pub const fn amounts(&self) -> Amounts {
        self.amounts
    }

    /// Simulation reactivation: invalidates old context without dropping intent.
    pub fn reactivate(&mut self) -> Result<Context, Error> {
        let epoch = self.epoch.checked_add(1).ok_or(Error::Overflow)?;
        if let Some(mut effect) = self.pending {
            if !effect.uncertain {
                let revision = self.revision.checked_add(1).ok_or(Error::Overflow)?;
                effect.uncertain = true;
                self.pending = Some(effect);
                self.revision = revision;
            }
        }
        self.epoch = epoch;
        Ok(self.context())
    }

    fn scope(&self, ctx: Context, id: u128) -> Result<(), Error> {
        if ctx.key != self.key {
            return Err(Error::ForeignScope);
        }
        if ctx.epoch != self.epoch {
            return Err(Error::StaleWriter);
        }
        if id == 0 {
            return Err(Error::InvalidIdentity);
        }
        Ok(())
    }

    fn next_revision(&self, ctx: Context) -> Result<u64, Error> {
        if ctx.revision != self.revision {
            return Err(Error::StaleRevision);
        }
        self.revision.checked_add(1).ok_or(Error::Overflow)
    }

    /// Admit intent only. Money quantities change only after a matching receipt.
    /// Only Admitted means a new intent; a replay never authorizes redispatch.
    /// Identical retries may return a recorded outcome without a new revision.
    pub fn begin(&mut self, ctx: Context, id: u128, command: Command) -> Result<Outcome, Error> {
        self.scope(ctx, id)?;
        if let Some(&(prior, decision)) = self.completed.get(&id) {
            return if prior == command {
                Ok(outcome(decision))
            } else {
                Err(Error::Conflict)
            };
        }
        if let Some(effect) = self.pending {
            if effect.id == id {
                return if effect.command == command {
                    Ok(if effect.uncertain {
                        Outcome::Uncertain
                    } else {
                        Outcome::Pending
                    })
                } else {
                    Err(Error::Conflict)
                };
            }
            return Err(Error::Busy);
        }
        let revision = self.next_revision(ctx)?;
        self.amounts.apply(command)?;
        self.pending = Some(Effect {
            id,
            command,
            uncertain: false,
        });
        self.revision = revision;
        Ok(Outcome::Admitted)
    }

    pub fn mark_uncertain(&mut self, ctx: Context, id: u128) -> Result<Outcome, Error> {
        self.scope(ctx, id)?;
        if let Some(&(_, decision)) = self.completed.get(&id) {
            return Ok(outcome(decision));
        }
        let mut effect = self
            .pending
            .filter(|e| e.id == id)
            .ok_or(Error::UnknownEffect)?;
        if effect.uncertain {
            return Ok(Outcome::Uncertain);
        }
        let revision = self.next_revision(ctx)?;
        effect.uncertain = true;
        self.pending = Some(effect);
        self.revision = revision;
        Ok(Outcome::Uncertain)
    }

    /// Receipt authentication belongs to an external authority, not this model.
    /// The caller supplies simulated evidence; scope, identity and content must match.
    pub fn resolve(
        &mut self,
        ctx: Context,
        id: u128,
        command: Command,
        decision: Decision,
    ) -> Result<Outcome, Error> {
        self.scope(ctx, id)?;
        if let Some(&(prior, recorded)) = self.completed.get(&id) {
            return if prior == command && recorded == decision {
                Ok(outcome(recorded))
            } else {
                Err(Error::Conflict)
            };
        }
        let effect = self
            .pending
            .filter(|e| e.id == id)
            .ok_or(Error::UnknownEffect)?;
        if effect.command != command {
            return Err(Error::Conflict);
        }
        let revision = self.next_revision(ctx)?;
        let next = match decision {
            Decision::Confirmed => self.amounts.apply(command)?,
            Decision::DefinitivelyFailed => self.amounts,
        };
        self.completed.insert(id, (command, decision));
        self.amounts = next;
        self.pending = None;
        self.revision = revision;
        Ok(outcome(decision))
    }
}

const fn outcome(decision: Decision) -> Outcome {
    match decision {
        Decision::Confirmed => Outcome::Confirmed,
        Decision::DefinitivelyFailed => Outcome::Failed,
    }
}
