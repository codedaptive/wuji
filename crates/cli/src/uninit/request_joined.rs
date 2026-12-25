use gitio::Git;
use wuji_api::GitHistory;
use wuji_types::{GitError, MergeTreeOutcome, Oid};

use verbs::config::{with_receipts, Config};

pub fn request_joined(
    git: &Git,
    config: &Config,
    tip: &Oid,
    zone: Option<&Oid>,
    base: Option<&Oid>,
) -> Result<bool, GitError> {
    let Some(zone) = zone else { return Ok(false) };
    if git.is_ancestor(tip, zone)? {
        return Ok(true);
    }
    let Some(merged) = git.merge_base(zone, tip)? else { return Ok(false) };
    let from = match base {
        Some(record) if git.is_ancestor(record, tip)? && !git.is_ancestor(record, &merged)? => record,
        _ => &merged,
    };
    let (tree, files) = match git.merge_tree(zone, Some(from), zone, tip)? {
        MergeTreeOutcome::Clean(tree) => (tree, Vec::new()),
        MergeTreeOutcome::Conflicted { tree, files } => (tree, files),
    };
    let differing = git.changed_files(zone, &tree)?;
    Ok(with_receipts(config, |receipts| files.iter().chain(&differing).all(|path| receipts.0(path))))
}
