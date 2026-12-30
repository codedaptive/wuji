use super::{LockNeed, VerbKind, VerbSpec};

pub const CONFIG_RELOCATE_SPEC: VerbSpec = VerbSpec {
    name: "config-relocate",
    kind: VerbKind::Setup,
    lock: LockNeed::NoLock,
    needs_config: false,
    usage: "ccwuji config-relocate [--json]",
};
