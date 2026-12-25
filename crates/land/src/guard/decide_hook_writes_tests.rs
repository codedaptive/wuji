// codechi:test zut
//! decide_hook_writes: each mix of Missing, Wuji and Foreign, with literal paths and the hook names the contract
//! gives (reference-transaction first, pre-push second, then a chain hook such as pre-commit).

use std::path::PathBuf;

use super::decide_hook_writes::decide_hook_writes;
use wuji_types::{GuardError, HookState};

const NAMES: [&str; 2] = ["reference-transaction", "pre-push"];
const CHAINED: [&str; 3] = ["reference-transaction", "pre-push", "pre-commit"];

fn hooks(first: HookState, second: HookState) -> [(PathBuf, HookState); 2] {
    [(PathBuf::from("/hooks/reference-transaction"), first), (PathBuf::from("/hooks/pre-push"), second)]
}

fn chained(first: HookState, second: HookState, third: HookState) -> [(PathBuf, HookState); 3] {
    let [a, b] = hooks(first, second);
    [a, b, (PathBuf::from("/hooks/pre-commit"), third)]
}

#[test]
fn both_missing_write_both_scripts() {
    assert_eq!(
        decide_hook_writes(&hooks(HookState::Missing, HookState::Missing), &NAMES).unwrap(),
        vec![
            (PathBuf::from("/hooks/reference-transaction"), Some("reference-transaction")),
            (PathBuf::from("/hooks/pre-push"), Some("pre-push")),
        ]
    );
}

#[test]
fn both_wuji_only_set_modes() {
    assert_eq!(
        decide_hook_writes(&hooks(HookState::Wuji, HookState::Wuji), &NAMES).unwrap(),
        vec![(PathBuf::from("/hooks/reference-transaction"), None), (PathBuf::from("/hooks/pre-push"), None)]
    );
}

#[test]
fn missing_and_wuji_mixed_write_only_the_missing_one() {
    assert_eq!(
        decide_hook_writes(&hooks(HookState::Wuji, HookState::Missing), &NAMES).unwrap(),
        vec![
            (PathBuf::from("/hooks/reference-transaction"), None),
            (PathBuf::from("/hooks/pre-push"), Some("pre-push")),
        ]
    );
    assert_eq!(
        decide_hook_writes(&hooks(HookState::Missing, HookState::Wuji), &NAMES).unwrap(),
        vec![
            (PathBuf::from("/hooks/reference-transaction"), Some("reference-transaction")),
            (PathBuf::from("/hooks/pre-push"), None),
        ]
    );
}

#[test]
fn a_third_missing_hook_is_written_with_its_name() {
    assert_eq!(
        decide_hook_writes(&chained(HookState::Wuji, HookState::Wuji, HookState::Missing), &CHAINED).unwrap(),
        vec![
            (PathBuf::from("/hooks/reference-transaction"), None),
            (PathBuf::from("/hooks/pre-push"), None),
            (PathBuf::from("/hooks/pre-commit"), Some("pre-commit")),
        ]
    );
}

#[test]
fn foreign_first_is_refused_naming_it() {
    let result = decide_hook_writes(&hooks(HookState::Foreign, HookState::Missing), &NAMES);
    assert!(matches!(
        result,
        Err(GuardError::ForeignHook { ref path }) if path == &PathBuf::from("/hooks/reference-transaction")
    ));
}

#[test]
fn foreign_second_is_refused_naming_it() {
    let result = decide_hook_writes(&hooks(HookState::Wuji, HookState::Foreign), &NAMES);
    assert!(matches!(result, Err(GuardError::ForeignHook { ref path }) if path == &PathBuf::from("/hooks/pre-push")));
}

#[test]
fn both_foreign_name_the_first() {
    let result = decide_hook_writes(&hooks(HookState::Foreign, HookState::Foreign), &NAMES);
    assert!(matches!(
        result,
        Err(GuardError::ForeignHook { ref path }) if path == &PathBuf::from("/hooks/reference-transaction")
    ));
}

#[test]
fn a_foreign_third_is_named_when_first_in_order() {
    for (states, expected) in [
        ([HookState::Missing, HookState::Wuji, HookState::Foreign], "/hooks/pre-commit"),
        ([HookState::Wuji, HookState::Foreign, HookState::Foreign], "/hooks/pre-push"),
    ] {
        let [first, second, third] = states;
        let result = decide_hook_writes(&chained(first, second, third), &CHAINED);
        assert!(
            matches!(result, Err(GuardError::ForeignHook { ref path }) if path == &PathBuf::from(expected)),
            "{expected}"
        );
    }
}
