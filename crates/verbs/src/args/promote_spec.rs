use super::{LockNeed, VerbKind, VerbSpec};

pub const PROMOTE_SPEC: VerbSpec = VerbSpec {
    name: "promote",
    kind: VerbKind::Harness,
    lock: LockNeed::Land,
    needs_config: true,
    usage: "ccwuji promote <branch> <commit> --actor <name> [--key <operation key>] [--json]",
};
