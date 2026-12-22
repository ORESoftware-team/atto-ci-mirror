//! Integration tests exercising the public API of `ah-escrow` as an
//! external crate would: std-only, deterministic, no crate internals.

use ah_escrow::State;

#[test]
fn happy_path_transitions_are_permitted() {
    assert!(State::Proposed.can_transition_to(State::Held));
    assert!(State::Held.can_transition_to(State::Released));
    assert!(State::Held.can_transition_to(State::Returned));
}

#[test]
fn skip_and_backward_transitions_are_rejected() {
    assert!(!State::Proposed.can_transition_to(State::Released));
    assert!(!State::Proposed.can_transition_to(State::Returned));
    assert!(!State::Held.can_transition_to(State::Proposed));
}

#[test]
fn terminal_states_have_no_outgoing_transitions() {
    assert!(!State::Released.can_transition_to(State::Returned));
    assert!(!State::Released.can_transition_to(State::Held));
    assert!(!State::Returned.can_transition_to(State::Released));
    assert!(!State::Returned.can_transition_to(State::Proposed));
}

#[test]
fn disputed_escrow_can_still_resolve() {
    assert!(State::Disputed.can_transition_to(State::Released));
    assert!(State::Disputed.can_transition_to(State::Returned));
    assert!(!State::Disputed.can_transition_to(State::Held));
}
