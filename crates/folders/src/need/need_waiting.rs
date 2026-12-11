//! Adds the paths a folder needs to its cone and to its record's needed list, and records each widening, waiting
//! the caller's bound for a held folders lock.
//! No unit test: it takes the folders lock, runs git and reads and writes the record file and needs.jsonl;
//! need_paths_tests, need_path_tests, add_needed_tests, need_record_for_tests and cone_folders_tests cover its
//! decisions. In throwaway repositories: tests/folders/need.rs covers the needs.jsonl lines (one per widening, none
//! for a repeat, the one line a repeat appends after a record written with no line) and a nested file (its parent
//! folder in the cone, the file in the record); tests/folders/need_many.rs covers several paths, a refused path,
//! duplicates, the empty list and a repeat that still runs sparse_add; tests/folders/whole.rs a whole folder
//! (recorded and logged, no sparse_add, "." refused); tests/folders/root_files.rs a top-level file (recorded, no
//! sparse_add); tests/folders/partner_base.rs a need keeping the record's partners; tests/folders/zone_paths.rs a
//! need keeping a zone record's merge.

use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::PidProbe;

use super::{add_needed, append_need_line, need_paths, need_record_for, read_need_log, Needed};
use crate::make::{git_cone, read_record_and_partners, with_folders_lock, write_folder_record, FolderError};
use crate::plan::is_whole;
use crate::record::RecordRead;

/// Adds `paths` to the folder at `folder` for `actor`, who asked and is written to the needs.jsonl lines. Cleans
/// them first through need_paths, before any lock: an empty list, "." or a path gitio's sparse_add would refuse
/// is refused as Plan with nothing written, and a path given twice counts once. Under the folders lock, keyed
/// `folders:need:<git dir>`: a live holder is waited for up to `folders_wait`, then refused as Lock (a zero bound
/// refuses at once); a dead holder's lock is taken over without waiting. Under it: reads the folder's record once,
/// with its volume, partners and merge, refusing a worktree with none as NotAFolder; writes it once, with every
/// path not already needed added and the volume, partners and merge it read, only when one was added. Then each
/// path's line (need_record_for, at one time now) goes to `<common>/wuji/needs.jsonl`: always for an added path;
/// for an already needed one only when the file holds no line for this zone, request and path (a line that does
/// not parse is no match), which mends a need killed between its record write and its line. Then one sparse_add
/// of the cone git_cone gives for every given path, the already needed included, so a repeat finishes a need
/// killed before sparse_add. A top-level file adds nothing to the cone (cone mode already checks those out and
/// git's cone-mode add refuses them); a nested file adds its parent folder (SPEC-folders, "What goes to git's
/// cone"). sparse_add is skipped when the cone is empty, and so is git_cone when the folder is whole (its record's
/// work-order and needed paths hold "."), since git refuses sparse_add in a folder that is not sparse.
///
/// The order is record, lines, sparse_add. A repeat make refills the folder to the recorded cone, needed paths
/// included (unless its index has unmerged entries). Returns the record as it now is and the paths added.
///
/// The caller runs oplog::recover first, as apply requires: with_folders_lock may apply a takeover op or
/// guard-removal ops.
pub fn need_waiting(
    git: &Git,
    folder: &Path,
    paths: &[String],
    actor: &str,
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<Needed, FolderError> {
    let clean = need_paths(paths).map_err(FolderError::Plan)?;
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let common = git.common_dir().map_err(FolderError::Git)?;
    with_folders_lock(git, &common, &format!("folders:need:{}", git_dir.display()), folders_wait, pids, || {
        let read = read_record_and_partners(&git_dir)?.ok_or_else(|| FolderError::NotAFolder {
            path: folder.to_path_buf(),
            reason: "a worktree with no Wuji folder record".to_string(),
        })?;
        let mut record = read.record.clone();
        let mut added = Vec::new();
        for path in &clean {
            if let Some(new) = add_needed(&record, path) {
                record = new;
                added.push(path.clone());
            }
        }
        if !added.is_empty() {
            write_folder_record(&git_dir, &RecordRead { record: record.clone(), ..read })?;
        }
        let logged = if added.len() < clean.len() { read_need_log(&common)?.records } else { Vec::new() };
        let now = oplog::unix_now();
        for path in &clean {
            if added.contains(path)
                || !logged.iter().any(|r| r.zone == record.zone && r.request == record.request && &r.path == path)
            {
                append_need_line(&common, &need_record_for(&record, path, actor, now))?;
            }
        }
        if is_whole(record.work_order_paths.iter().chain(&record.needed_paths)) {
            return Ok(Needed { record, added });
        }
        let cone = git_cone(git, folder, &record.base, &clean)?;
        if !cone.is_empty() {
            git.sparse_add(folder, &cone).map_err(FolderError::Git)?;
        }
        Ok(Needed { record, added })
    })
}
