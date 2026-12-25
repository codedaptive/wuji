use super::{LockNeed, VerbKind, VerbSpec};

pub const HELP_SPEC: VerbSpec = VerbSpec {
    name: "help",
    kind: VerbKind::Setup,
    lock: LockNeed::NoLock,
    needs_config: false,
    usage: "ccwuji help [<verb>] [--json]",
};
