//! Tears down the listed Wuji folders that are gone and whose branch has joined, holds those whose last snapshot holds
//! work their branch lacks or whose snapshot or tip tree git cannot read, touching nothing of them, and deletes the
//! refs a sweep picks, in one op-log op, then packs the store: closed requests' snapshot refs (attempts' included),
//! replay-record refs (`refs/wuji/replayed/<zone>/<source>`) of zones the caller no longer lists, joined leftover
//! request branches with their snapshot refs, and the caller's extra refs, which may name dropped refs
//! (`refs/wuji/dropped/`); and names the listed folders it cannot reach, touching nothing of them. A dropped ref is
//! never picked unless named as an extra ref.
//! No unit test: it runs git and appends to the op log; leftover_branches_tests, joined_leftovers_tests,
//! extra_ref_verdict_tests, stale_replayed_refs_tests, sweep_pick_tests and closed_snap_refs_tests cover the choice,
//! and sweep_refs_op_tests the op as data.
//! tests/folders/attempts_sweep.rs covers, in a throwaway repository: a closed request's attempts' trysnap refs are
//! deleted with its snapshot ref in one folder-sweep-refs op, and an open request's (its request branch or an
//! attempt branch present) are kept; the trysnap refs drop_attempts_set_aside and remove_set_aside leave are deleted; with only a
//! hand-made `try/<zone>/<request>/01` ref left, which is not an attempt, the snapshot and trysnap refs are deleted
//! and that ref is untouched. tests/folders/sweeps.rs covers: a joined req/ branch with no worktree is deleted with
//! its snapshot ref in one folder-sweep-refs op in wuji/oplog.jsonl; a joined branch with a worktree, and one not
//! joined, are kept; a caller's extra ref is deleted, an absent one skipped, and a refs/heads/ or protected one
//! refused with nothing deleted; a dropped ref is kept, and deleted when named as an extra ref; maintenance runs,
//! also when there is nothing to sweep and no op is logged; a ref moved between its read and the op gives RefMoved
//! with nothing deleted; a gone, joined folder is torn down in one folder-sweep-refs op, its branch and snapshot ref
//! deleted and its entry gone; a gone, joined folder whose last snapshot's tree differs from its branch tip's is
//! held with its why, its entry, branch, snapshot ref and record kept and no op logged
//! (sweep_holds_gone_joined_folder_with_differing_snapshot), also when its snapshot commit is not UTF-8
//! (sweep_holds_gone_joined_folder_with_non_utf8_snapshot), and one whose snapshot tree git cannot read is held the
//! same way with gitio's error text as its why (sweep_holds_gone_joined_folder_with_unreadable_snapshot_tree); a gone
//! folder whose teardown refuses stops the sweep at that folder with no ref moved, the folders after it untouched, and
//! the next sweep finishes them; a gone folder whose branch is not joined is left alone; a request folder whose parent
//! refuses reading (Unix, mode 000) is named unreachable with its branch, snapshot ref, record and files kept; and a
//! gone folder whose record names another volume is named unreachable, with its branch, snapshot ref and record kept.
//! tests/folders/sweeps_replayed.rs covers replay-record refs: those of zones not in the zone list are deleted in one
//! folder-sweep-refs op, a listed zone's are kept, and a zone dropped from the list loses its refs in the next sweep.

use gitio::Git;
use oplog::{new_op_id, unix_now, ApplyOutcome, ProtectedRef};

use super::{hold_differing, joined_leftovers, leftover_branches, sweep_folders, sweep_pick, sweep_refs_op, SweptRefs};
use crate::make::{failed_op_refusal, FolderError};
use crate::teardown::apply_teardown;

/// Reads every ref and the worktrees git lists, and classifies the worktrees with sweep_folders: the folders it
/// cannot reach are named in `unreachable`, in list order, and nothing of them is touched; every listed worktree
/// keeps its branch checked out except a gone Wuji folder's. Then keeps the leftover_branches results (branches
/// checked out in no listed worktree) that joined_leftovers chooses from their merge bases with their zone tips
/// (contained, so joined). hold_differing then takes each gone folder whose branch is among them, in list order:
/// one whose last snapshot's tree differs from its branch tip's, or whose snapshot or tip tree git cannot read, is
/// held in `held` with its why, and its leftover leaves the joined ones, so neither its branch nor its snapshot ref
/// is picked; the others are torn down. Any other gone folder is left alone. sweep_pick picks from `refs`, `zones`
/// (Wuji's config zones: replay-record refs of any other zone are picked), the joined leftovers, `extra_refs` (which
/// may name refs under refs/wuji/dropped/; no other source picks a dropped ref) and `protected`; when it picks any,
/// one folder-sweep-refs op runs through apply_teardown with `protected`: its intent is logged, its step tears the
/// gone folders down, then the picked refs are deleted in its transaction. Then git maintenance runs, whether or not
/// anything was swept.
///
/// `deleted` holds the deleted refnames, `gone` the torn-down folders' paths as git listed them and `held` the held
/// folders, also when nothing is picked. A refused extra ref is ExtraRefRefused before any op. A folder whose
/// teardown refuses stops the step: its error comes back (Git naming that folder when git refused; Io naming its
/// lock file when the lock file could not be read, deleted or written back), the op closes refused by its step and
/// no ref is deleted; the folders before it stay torn down, and the next sweep finishes the rest. A Failed op is what
/// failed_op_refusal reads from its record (RefMoved or StepRefused), or else RefMoved naming the first picked ref and
/// where it is now; the op deleted nothing. The op's
/// key is unique, so Repeated cannot come back; it is taken as Done. The caller holds the lock and runs
/// oplog::recover first; sweep_refs takes no lock itself.
pub fn sweep_refs(
    git: &Git,
    actor: &str,
    zones: &[String],
    extra_refs: &[String],
    protected: &[ProtectedRef],
) -> Result<SweptRefs, FolderError> {
    let refs = git.list_refs("refs/").map_err(FolderError::Git)?;
    let worktrees = git.worktree_list().map_err(FolderError::Git)?;
    let (checked_out, gone, unreachable) = sweep_folders(git, worktrees)?;
    let candidates = leftover_branches(&refs, &checked_out)
        .into_iter()
        .map(|leftover| {
            let base = git.merge_base(&leftover.tip, &leftover.zone_tip).map_err(FolderError::Git)?;
            Ok((leftover, base))
        })
        .collect::<Result<Vec<_>, FolderError>>()?;
    let mut joined = joined_leftovers(candidates);
    let (teardowns, held) = hold_differing(git, &refs, gone, &mut joined)?;
    let picked = sweep_pick(&refs, zones, &joined, extra_refs, protected)?;
    if let Some((first, _)) = picked.first() {
        let common = git.common_dir().map_err(FolderError::Git)?;
        let op = sweep_refs_op(new_op_id(), actor.to_string(), unix_now(), &picked).map_err(FolderError::Git)?;
        if let ApplyOutcome::Failed(record) = apply_teardown(git, &common, &op, protected, &teardowns)? {
            return Err(match failed_op_refusal(&record) {
                Some(err) => err,
                None => FolderError::RefMoved {
                    refname: first.clone(),
                    at: git.read_ref(first).map_err(FolderError::Git)?,
                },
            });
        }
    }
    git.maintenance().map_err(FolderError::Git)?;
    // With nothing picked no op ran, so no folder was torn down.
    let gone = if picked.is_empty() { Vec::new() } else { teardowns.into_iter().map(|t| t.path).collect() };
    Ok(SweptRefs {
        deleted: picked.into_iter().map(|(refname, _)| refname).collect(),
        gone,
        unreachable,
        held,
    })
}
