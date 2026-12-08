//! The verb table's entry for `ccwuji absorb`.
//! A bare const; verbs_tests covers it.

use super::{LockNeed, VerbKind, VerbSpec};

pub const ABSORB_SPEC: VerbSpec = VerbSpec {
    name: "absorb",
    kind: VerbKind::Agent,
    lock: LockNeed::Join,
    needs_config: true,
    usage: "ccwuji absorb [--key <key>] [--json]",
};
