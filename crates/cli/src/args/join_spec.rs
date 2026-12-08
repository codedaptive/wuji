//! The verb table's entry for `ccwuji join`.
//! A bare const; verbs_tests covers it.

use super::{LockNeed, VerbKind, VerbSpec};

pub const JOIN_SPEC: VerbSpec = VerbSpec {
    name: "join",
    kind: VerbKind::Agent,
    lock: LockNeed::Join,
    needs_config: true,
    usage: "ccwuji join [--with <zone>|<zone>/<request>]... [--key <operation key>] [--json]",
};
