use super::{LockNeed, VerbKind, VerbSpec};

pub const PUSH_SPEC: VerbSpec = VerbSpec {
    name: "push",
    kind: VerbKind::Harness,
    lock: LockNeed::Branch,
    needs_config: true,
    usage: "ccwuji push <branch> [--remote <name>] --actor <name> [--key <operation key>] [--json]",
};
