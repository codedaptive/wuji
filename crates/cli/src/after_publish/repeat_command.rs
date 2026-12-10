//! repeat_command: the same after-publish command again, which a refused or failed folder's next ends with.

use super::AfterPublishArgs;
use crate::report::next_word;

/// `ccwuji after-publish [<published>] [--move <zone>]... --actor <name>`, the --moves in their order; with no
/// published zone (after a hotfix), the --moves alone. Each zone goes in as a fill-in word (report::next_word): one
/// shell word printed, raw in --json.
pub fn repeat_command(args: &AfterPublishArgs) -> String {
    let zones: String = args
        .published
        .iter()
        .map(|zone| format!(" {}", next_word(zone)))
        .chain(args.moves.iter().map(|zone| format!(" --move {}", next_word(zone))))
        .collect();
    format!("ccwuji after-publish{zones} --actor <name>")
}
