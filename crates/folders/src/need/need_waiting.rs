//! Adds a path a folder needs to its cone and to its record's needed list, and records the widening, waiting the
//! caller's bound for a held folders lock.
//! No unit test: it takes the folders lock, runs git and reads and writes the record file and needs.jsonl;
//! need_path_tests, add_needed_tests, need_record_for_tests and cone_folders_tests cover its decisions. The
//! integration group is to cover, in a throwaway repository: need_waiting adds the path to the folder's cone and to its
//! record's needed_paths; a second need of the same path changes nothing and does not fail; a record written but
//! sparse_add not run is finished by a repeat need; a plain worktree with no record refuses with NotAFolder; a
//! repeated make after need keeps the needed path in the cone. tests/folders/root_files.rs covers a top-level
//! file: recorded, with no sparse_add; tests/folders/partner_base.rs covers a need keeping the record's partners;
//! tests/folders/zone_paths.rs covers a need keeping a zone record's merge;
//! tests/folders/need.rs covers the needs.jsonl lines: one per widening, none for a repeat, and the one line a
//! repeat appends after a record written with no line, and a nested file: its parent folder in the cone, the file
//! in the record. tests/folders/whole.rs covers a need on a whole folder: recorded and logged, no sparse_add, and "."
//! refused.

use std::path::Path;
use std::time::Duration;

use gitio::Git;
use oplog::PidProbe;

use super::{add_needed, append_need_line, need_path, need_record_for, read_need_log};
use crate::make::{git_cone, read_record_and_partners, with_folders_lock, write_folder_record, FolderError};
use crate::plan::is_whole;
use crate::record::{FolderRecord, RecordRead};

/// Adds `path` to the folder at `folder` for `actor`, who asked and is written to the needs.jsonl line: cleans it
/// through need_path, which refuses a path gitio's sparse_add would refuse only after the record was written, and
/// "." itself, so a refused path writes nothing. Under the folders lock, keyed `folders:need:<git dir>`: a live
/// holder is waited for up to `folders_wait`, then refused as Lock (a zero bound refuses at once); a dead holder's
/// lock is taken over without waiting. Under it: reads the folder's record with its volume, partners and merge, refusing a worktree with none as NotAFolder; writes the record with `path`
/// added to needed_paths, and the volume, partners and merge it read, unless the path is already there; appends the widening's
/// line (need_record_for, at the time now) to `<common>/wuji/needs.jsonl`; then adds `path` to the cone with
/// sparse_add, unless git_cone leaves nothing: a top-level file is left out (cone mode already checks those out and git's cone-mode add refuses
/// them, so the record alone carries it); a nested file widens the cone by its parent folder (SPEC-folders, "What
/// goes to git's cone"). A whole folder (its record's work-order and needed paths hold ".") gets no git_cone and
/// no sparse_add, which git refuses in a folder that is not sparse: every path is already in it, so the record and
/// the line carry the need. Returns the record as it now is.
///
/// The order is record, then line, then sparse_add, so an interrupted need leaves a record naming the path and
/// perhaps no line. A repeat need finds the path already needed and leaves the record unchanged without an
/// error; it appends the line only when needs.jsonl holds none for this zone, request and path (a line that does
/// not parse is no match), so a widening is logged once; then it runs sparse_add again (unless the folder is whole
/// or git_cone leaves nothing), which is safe to repeat. A repeat make refills the folder to the recorded cone, needed paths
/// included (unless its index has unmerged entries).
///
/// The caller runs oplog::recover first, as apply requires: with_folders_lock may apply a takeover op or
/// guard-removal ops.
pub fn need_waiting(
    git: &Git,
    folder: &Path,
    path: &str,
    actor: &str,
    pids: &dyn PidProbe,
    folders_wait: Duration,
) -> Result<FolderRecord, FolderError> {
    let clean = need_path(path).map_err(FolderError::Plan)?;
    let git_dir = git.git_dir(folder).map_err(FolderError::Git)?;
    let common = git.common_dir().map_err(FolderError::Git)?;
    with_folders_lock(git, &common, &format!("folders:need:{}", git_dir.display()), folders_wait, pids, || {
        let read = read_record_and_partners(&git_dir)?.ok_or_else(|| FolderError::NotAFolder {
            path: folder.to_path_buf(),
            reason: "a worktree with no Wuji folder record".to_string(),
        })?;
        let record = match add_needed(&read.record, &clean) {
            Some(new) => {
                write_folder_record(&git_dir, &RecordRead { record: new.clone(), ..read })?;
                append_need_line(&common, &need_record_for(&new, &clean, actor, oplog::unix_now()))?;
                new
            }
            None => {
                let existing = read.record;
                let logged = read_need_log(&common)?.records.iter().any(|r| {
                    r.zone == existing.zone && r.request == existing.request && r.path == clean
                });
                if !logged {
                    append_need_line(&common, &need_record_for(&existing, &clean, actor, oplog::unix_now()))?;
                }
                existing
            }
        };
        if is_whole(record.work_order_paths.iter().chain(&record.needed_paths)) {
            return Ok(record);
        }
        let cone = git_cone(git, folder, &record.base, std::slice::from_ref(&clean))?;
        if !cone.is_empty() {
            git.sparse_add(folder, &cone).map_err(FolderError::Git)?;
        }
        Ok(record)
    })
}
