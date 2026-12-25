//! bring_zone_folder: one zone's folder brought from the commit it stands on to its zone branch's tip. Called by
//! bring_or_leave: for run_after_publish after land's after_publish answered Ok, whether the zone Moved, was Current
//! or Conflicted, and for join and restore through follow_zone_folder.
//! Composed from gitio and the op log's records only: read_ref, then move_zone_folder (index_tree, commit_info and
//! folder_move_with_receipts with the config's receipts; it moves the folder's files and index, never HEAD). No branch
//! op is written, since the branch is already at the tip, and nothing is checked or saved first.
//! The folder stands on the first value, newest first, that zone/<zone> has held (zone_values) whose tree equals its
//! index's tree (find_zone_old); it moves from that tree to the tip's, so git refuses an unstaged edit or an untracked
//! file that is not a receipt in the way and no file but a receipt changes. An index matching no value holds staged
//! changes, or stands nowhere the branch has been: it is refused, never moved from a guessed commit. A folder on a
//! partner merge (ccwuji folder refresh --with) matches no value here, since the merge is not one: refresh_plain brings
//! it back itself, with the merge its record names as a further value.
//! An index equal to a tree the zone branch held is taken as the folder standing there. A folder set on purpose to
//! an older zone value V (its index and files at V's tree, as by restoring every path from V) is therefore brought to
//! the tip like a folder lagging behind; nothing is lost, since V's content is a commit the zone branch held.
//! No sibling test: it runs git on a real folder; find_zone_old_tests (the staged-edit loss case as data) and
//! zone_values_tests cover its decisions.
//! The integration tests crates/cli/tests/across_kits/after_publish/moves.rs and refusals.rs cover, with the ccwuji
//! binary:
//! - the staged-edit loss run: a staged edit at a path the tip changes refuses that folder,
//!   "matches no commit", the edit kept in its index and files, exit 3;
//! - zone b's folder, made before r3 joined, ends with r3's change;
//! - a folder several joins behind is brought to the tip from the commit it stands on;
//! - a folder left on a pre-replay tip by a refused repeat is found through the op log and brought to the tip;
//! - the folders of Current and Conflicted zones are brought to the tip;
//! - a folder already at the tip: nothing moves;
//! - an unstaged edit in the way, and an unmerged index, each refuse that folder with nothing changed;
//! - no branch op is written for a folder move.

use std::path::Path;

use gitio::Git;
use wuji_types::OpRecord;

use super::{move_zone_folder, zone_values, ZoneFolderOutcome};
use crate::config::Config;

/// `folder`'s outcome: the tip of refs/heads/zone/<zone> is read (missing or unreadable is Failed), then
/// move_zone_folder with `config` over zone_values(`records`, the zone's ref, the tip) to the tip. Any git failure is
/// Failed with its why in the cli's words, an outcome like the others, so after-publish goes on to its other zones
/// whatever this answers.
pub fn bring_zone_folder(
    git: &Git,
    config: &Config,
    records: &[OpRecord],
    zone: &str,
    folder: &Path,
) -> ZoneFolderOutcome {
    let failed = |why: String| ZoneFolderOutcome::Failed { folder: folder.to_path_buf(), why };
    let zone_ref = format!("refs/heads/zone/{zone}");
    match git.read_ref(&zone_ref) {
        Ok(Some(tip)) => move_zone_folder(git, config, folder, &zone_values(records, &zone_ref, &tip), &tip),
        Ok(None) => failed(format!("{zone_ref} does not exist")),
        Err(_) => failed(format!("git could not read {zone_ref}")),
    }
}
