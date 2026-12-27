use super::{LockNeed, VerbKind, VerbSpec};

pub const RELEASES_SPEC: VerbSpec = VerbSpec {
    name: "releases",
    kind: VerbKind::Harness,
    lock: LockNeed::NoLock,
    needs_config: true,
    usage: "ccwuji releases [--json] --actor <name>",
};
