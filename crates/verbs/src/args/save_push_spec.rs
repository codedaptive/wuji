use super::{LockNeed, VerbKind, VerbSpec};

pub const SAVE_PUSH_SPEC: VerbSpec = VerbSpec {
    name: "save-push",
    kind: VerbKind::Agent,
    lock: LockNeed::Join,
    needs_config: true,
    usage: "ccwuji save-push [\"<sentence>\" [--path <path>]...] [--key <key>] [--json]",
};
