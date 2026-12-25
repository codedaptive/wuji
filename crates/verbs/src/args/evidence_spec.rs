use super::{LockNeed, VerbKind, VerbSpec};

pub const EVIDENCE_SPEC: VerbSpec = VerbSpec {
    name: "evidence",
    kind: VerbKind::Harness,
    lock: LockNeed::Land,
    needs_config: true,
    usage: "ccwuji evidence (add <name> <commit or change ID> [--detail <text>] [--file <path>] | list <commit or \
            change ID>) --actor <name> [--key <operation key>] [--json]",
};
