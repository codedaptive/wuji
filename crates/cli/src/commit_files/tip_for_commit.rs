use std::path::{Path, PathBuf};

use gitio::Git;
use wuji_api::{GitFolder, GitObjects, GitRefs};
use wuji_types::{IndexTreeError, Oid};

use super::read_pending_commit::read_pending_commit;
use super::{stopped_run_refusal, zone_off_tip_refusal};
use crate::record_for_verb;
use verbs::context::FolderContext;
use verbs::report::{failure_report, Report};
use verbs::zone_folder_move::{find_zone_old, zone_values, ZoneOld};

const VERB: &str = "commit-files";

pub(super) fn tip_for_commit(
    git: &Git,
    folder: &FolderContext,
    marker: &Path,
    paths: &[PathBuf],
) -> Result<(Oid, bool), Report> {
    let (zone, top) = (record_for_verb(VERB, folder)?.zone.as_str(), folder.toplevel.as_path());
    let failed = |what: String| failure_report(VERB, &format!("{what}; no commit was written and no ref moved"));
    let zone_ref = format!("refs/heads/zone/{zone}");
    let tip = match git.read_ref(&zone_ref) {
        Ok(Some(tip)) => tip,
        Ok(None) => return Err(failed(format!("{zone_ref} does not exist"))),
        Err(_) => return Err(failed(format!("git could not read {zone_ref}"))),
    };
    let shown = top.display();
    let index_tree = git.index_tree(top).map_err(|error| match error {
        IndexTreeError::Unmerged { .. } => failed(format!("the zone folder {shown}'s index holds unmerged paths")),
        IndexTreeError::Git(_) => failed(format!("git could not read the zone folder {shown}'s index")),
    })?;
    let tip_tree = git.commit_info(&tip).map_err(|_| failed(format!("git could not read commit {tip}")))?.tree;
    let records =
        crate::read_local_op_log(&folder.common).map_err(|_| failed("the op log could not be read".to_string()))?;
    let tree_of = |value: &Oid| git.commit_info(value).ok().map(|info| info.tree);
    let old = find_zone_old(&index_tree, &tip_tree, &zone_values(&records, &zone_ref, &tip), tree_of);
    let staged_on = (old == ZoneOld::NoMatch).then(|| read_pending_commit(git, marker, &index_tree, paths)).flatten();
    match (staged_on, zone_off_tip_refusal(zone, top, &tip, &old)) {
        (Some(staged_on), _) if staged_on == tip => Ok((tip, index_tree == tip_tree)),
        (Some(staged_on), _) => Err(stopped_run_refusal(zone, top, &staged_on, &tip, paths)),
        (None, Some(refusal)) => Err(refusal),
        (None, None) => Ok((tip, index_tree == tip_tree)),
    }
}
