//! The verb table's entry for `ccwuji publish-hotfix`.
//! A bare const; verbs_tests covers it.

use super::{LockNeed, VerbKind, VerbSpec};

pub const PUBLISH_HOTFIX_SPEC: VerbSpec = VerbSpec {
    name: "publish-hotfix",
    kind: VerbKind::Harness,
    lock: LockNeed::Land,
    needs_config: true,
    usage: "ccwuji publish-hotfix <commit> [--no-push] [--catch-up] --actor <name> [--key <operation key>] [--json]",
};
