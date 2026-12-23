use super::{LockNeed, VerbKind, VerbSpec};

pub const ZONE_SPEC: VerbSpec = VerbSpec {
    name: "zone",
    kind: VerbKind::Harness,
    lock: LockNeed::Folders,
    needs_config: true,
    usage: "ccwuji zone set <zone>=[<path>[,<path>...]] [--root-file <file>]... [--root-files-none] [--add] \
            --actor <name> [--key <operation key>] [--json]",
};
