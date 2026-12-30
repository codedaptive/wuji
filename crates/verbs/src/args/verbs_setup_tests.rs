// codechi:test zit
use super::{LockNeed, VerbKind, VerbSpec, VERBS};

fn verb(name: &str) -> &'static VerbSpec {
    VERBS.iter().find(|spec| spec.name == name).expect("the verb is in the table")
}

#[test]
fn config_relocate_is_a_setup_verb_without_lock_or_config() {
    let relocate = verb("config-relocate");
    assert_eq!(relocate.kind, VerbKind::Setup);
    assert_eq!(relocate.lock, LockNeed::NoLock);
    assert!(!relocate.needs_config);
    assert_eq!(relocate.usage, "ccwuji config-relocate [--json]");
}

#[test]
fn install_is_a_setup_verb_without_lock_or_config() {
    let install = verb("install");
    assert_eq!(install.kind, VerbKind::Setup);
    assert_eq!(install.lock, LockNeed::NoLock);
    assert!(!install.needs_config);
    assert_eq!(
        install.usage,
        "ccwuji install [--no-place] [--target <harness>[,<harness>...]] [--mode skill] \
         [--location global|local] [-y] [--json]"
    );
}

#[test]
fn uninstall_is_a_setup_verb_without_lock_or_config() {
    let uninstall = verb("uninstall");
    assert_eq!(uninstall.kind, VerbKind::Setup);
    assert_eq!(uninstall.lock, LockNeed::NoLock);
    assert!(!uninstall.needs_config);
    assert_eq!(uninstall.usage, "ccwuji uninstall [--json]");
}

#[test]
fn help_is_a_setup_verb_without_lock_or_config() {
    let help = verb("help");
    assert_eq!(help.kind, VerbKind::Setup);
    assert_eq!(help.lock, LockNeed::NoLock);
    assert!(!help.needs_config);
    assert_eq!(help.usage, "ccwuji help [<verb>] [--json]");
}
