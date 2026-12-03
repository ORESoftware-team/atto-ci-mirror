//! Explicit simulation CLI parsing. Simulation-only domain primitives.
#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
    Status,
    Simulate,
}

pub fn parse(args: &[&str]) -> Option<Command> {
    match args {
        ["status"] => Some(Command::Status),
        ["simulate", "--sandbox"] => Some(Command::Simulate),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulation_requires_explicit_sandbox() {
        assert_eq!(parse(&["status"]), Some(Command::Status));
        assert_eq!(parse(&["simulate", "--sandbox"]), Some(Command::Simulate));
        assert_eq!(parse(&["simulate"]), None);
        assert_eq!(parse(&["simulate", "--live"]), None);
        assert_eq!(parse(&["status", "--live"]), None);
    }
}
