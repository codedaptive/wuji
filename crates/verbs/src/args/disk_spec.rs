use super::{LockNeed, VerbKind, VerbSpec};

pub const DISK_SPEC: VerbSpec = VerbSpec {
    name: "disk",
    kind: VerbKind::Harness,
    lock: LockNeed::NoLock,
    needs_config: true,
    usage: "ccwuji disk --actor <name> [--json]",
};
