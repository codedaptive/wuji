//! current_zone_records: a zone's replay records as they stand now, for a zone resolve. No unit test: it only reads
//! git. tests/after_publish_zit (resolving.rs) covers it: resolve_publishing_zone_deletes_consumed_record_in_its_move_op
//! reads the records its deletes expect, and resolve_two_conflicts_preserves_earlier_resolutions_in_folder_tree the
//! records a second pause's writes are built over.

use crate::after_publish::{replay_record_ref, ZoneRecord};
use gitio::{Git, GitError};

/// Lists `refs/wuji/replayed/<zone>/` (replay_record_ref with an empty source), in git's order, each with `behind`
/// false: a resolve orders no record against a held commit.
pub(crate) fn current_zone_records(git: &Git, zone: &str) -> Result<Vec<ZoneRecord>, GitError> {
    let listed = git.list_refs(&replay_record_ref(zone, ""))?;
    Ok(listed.into_iter().map(|(commit, refname)| ZoneRecord { refname, commit, behind: false }).collect())
}
