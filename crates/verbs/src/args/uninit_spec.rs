use super::{LockNeed, VerbKind, VerbSpec};

pub const UNINIT_SPEC: VerbSpec = VerbSpec {
    name: "uninit",
    kind: VerbKind::Harness,
    lock: LockNeed::NoLock,
    needs_config: false,
    usage: "ccwuji uninit --actor <name> [--key <operation key>] [--json]",
};
