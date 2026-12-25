use super::{LockNeed, VerbKind, VerbSpec};

pub const BACK_OUT_SPEC: VerbSpec = VerbSpec {
    name: "back-out",
    kind: VerbKind::Harness,
    lock: LockNeed::Land,
    needs_config: true,
    usage: "ccwuji back-out --actor <name> [--key <operation key>] [--json]",
};
