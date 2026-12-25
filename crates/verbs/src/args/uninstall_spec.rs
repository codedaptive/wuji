use super::{LockNeed, VerbKind, VerbSpec};

pub const UNINSTALL_SPEC: VerbSpec = VerbSpec {
    name: "uninstall",
    kind: VerbKind::Setup,
    lock: LockNeed::NoLock,
    needs_config: false,
    usage: "ccwuji uninstall [--json]",
};
