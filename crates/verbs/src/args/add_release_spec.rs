use super::{LockNeed, VerbKind, VerbSpec};

pub const ADD_RELEASE_SPEC: VerbSpec = VerbSpec {
    name: "add-release",
    kind: VerbKind::Harness,
    lock: LockNeed::NoLock,
    needs_config: true,
    usage: "ccwuji add-release ((--feature | --major | --version <X.Y>) [--from <rev> | --from <role>=<rev>]... \
            [--policy-at <commit>] [--dry-run] [--json] --actor <name> | --sample <name>)",
};
