//! Integration tests exercising the public API of `ah-platform-cli` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_platform_cli::{Command, parse};

#[test]
fn recognised_commands_parse() {
    assert_eq!(parse(&["status"]), Some(Command::Status));
    assert_eq!(parse(&["simulate", "--sandbox"]), Some(Command::Simulate));
}

#[test]
fn simulate_requires_the_explicit_sandbox_flag() {
    assert_eq!(parse(&["simulate"]), None);
    assert_eq!(parse(&["simulate", "--live"]), None);
}

#[test]
fn unknown_or_extra_arguments_are_rejected() {
    assert_eq!(parse(&[]), None);
    assert_eq!(parse(&["status", "--live"]), None);
    assert_eq!(parse(&["STATUS"]), None);
}
