use super::{LockNeed, VerbKind, VerbSpec};

pub const COMMIT_FILES_SPEC: VerbSpec = VerbSpec {
    name: "commit-files",
    kind: VerbKind::Harness,
    lock: LockNeed::FromFolder,
    needs_config: true,
    usage: "ccwuji commit-files <path>... [--message <text>] --actor <name> [--key <operation key>] [--json]",
};
