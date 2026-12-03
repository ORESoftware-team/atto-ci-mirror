#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    ReadOwnAccount,
    SimulateTransfer,
    LiveTransfer,
    IssueCard,
    OriginateLoan,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Principal {
    pub entity: u64,
    pub account: u64,
}

pub fn permits(principal: Principal, entity: u64, account: u64, action: Action) -> bool {
    principal.entity == entity
        && principal.account == account
        && matches!(action, Action::ReadOwnAccount | Action::SimulateTransfer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denies_cross_entity_and_cross_account() {
        let p = Principal {
            entity: 1,
            account: 2,
        };
        assert!(permits(p, 1, 2, Action::ReadOwnAccount));
        assert!(!permits(p, 2, 2, Action::ReadOwnAccount));
        assert!(!permits(p, 1, 3, Action::SimulateTransfer));
    }

    #[test]
    fn live_operations_always_denied() {
        let p = Principal {
            entity: 1,
            account: 2,
        };
        for action in [
            Action::LiveTransfer,
            Action::IssueCard,
            Action::OriginateLoan,
        ] {
            assert!(!permits(p, 1, 2, action));
        }
    }
}
