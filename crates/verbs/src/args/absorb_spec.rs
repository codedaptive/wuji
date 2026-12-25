use super::{LockNeed, VerbKind, VerbSpec};

pub const ABSORB_SPEC: VerbSpec = VerbSpec {
    name: "absorb",
    kind: VerbKind::Agent,
    lock: LockNeed::Join,
    needs_config: true,
    usage: "ccwuji absorb [--key <key>] [--json]",
};
