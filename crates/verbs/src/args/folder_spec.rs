use super::{LockNeed, VerbKind, VerbSpec};

pub const FOLDER_SPEC: VerbSpec = VerbSpec {
    name: "folder",
    kind: VerbKind::Harness,
    lock: LockNeed::Join,
    needs_config: true,
    usage: "ccwuji folder (new <path> --parent <branch> --branch <branch> --paths <path>... | zone <zone> <path> \
            [--start <commit>] | restart <zone> --start <commit> | request <zone> \
            <request> <path> --paths <path>... [--with <zone>|<zone>/<request>|<zone>@<commit>]... | remove <path> \
            [--drop | --force] | attempts <n> <dir> | keep <k> | drop | refresh <zone folder path> [--with <zone>]... \
            | release <request folder path> | widen <folder path> <path>... | narrow <folder path>) --actor <name> \
            [--key <operation key>] [--json]",
};
