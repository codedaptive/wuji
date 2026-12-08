//! repeat_command: the same after-publish command again, which a refused or failed folder's next ends with.

use super::AfterPublishArgs;

/// `ccwuji after-publish [<published>] [--move <zone>]... --actor <name>`, the --moves in their order; with no
/// published zone (after a hotfix), the --moves alone.
pub fn repeat_command(args: &AfterPublishArgs) -> String {
    let zones: String = args
        .published
        .iter()
        .map(|zone| format!(" {zone}"))
        .chain(args.moves.iter().map(|zone| format!(" --move {zone}")))
        .collect();
    format!("ccwuji after-publish{zones} --actor <name>")
}
