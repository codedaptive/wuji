//! squash_zone_next: the next of a zone folder's commit-files that committed, or found the paths already at the tip.

use crate::report::next_word;

/// `ccwuji squash <zone> --actor <name> carries it in the zone's next squash`, the zone going in as a fill-in word
/// (report::next_word), so the printed next shows it as one shell word and --json shows it raw.
pub(crate) fn squash_zone_next(zone: &str) -> String {
    format!("ccwuji squash {} --actor <name> carries it in the zone's next squash", next_word(zone))
}
