use super::{LockNeed, VerbKind, VerbSpec};

pub const WITHDRAW_SPEC: VerbSpec = VerbSpec {
    name: "withdraw",
    kind: VerbKind::Harness,
    lock: LockNeed::Land,
    needs_config: true,
    usage: "ccwuji withdraw <zone> [--only <request>] --actor <name> [--key <operation key>] [--json]",
};
