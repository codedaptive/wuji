//! args/folder_spec.rs's usage line for `ccwuji folder`, as the usage report prints it in next.
pub const FOLDER_USAGE: &str = "ccwuji folder (zone <zone> <path> [--start <commit>] | restart <zone> --start <commit> | request <zone> <request> <path> --paths \
    <path>... [--with <zone>|<zone>/<request>|<zone>@<commit>]... | remove <path> [--drop] | attempts <n> <dir> | keep <k> | \
    drop | refresh <zone folder path> [--with <zone>]... | release <request folder path> | widen <folder path> \
    <path>... | narrow <folder path>) --actor <name> [--key <operation key>] [--json]";
