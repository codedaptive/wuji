//! remove_every_folder: takes out every Wuji folder for `ccwuji uninit` (SPEC-folders WO-folders-5
//! "remove_every_folder"), one journalled folder-remove op per folder, in the teardown's order (WO-folders-8).
//! No unit test: it runs git and appends to the op log; order_every_folder_tests covers the order and
//! remove_every_op_tests the op as data. tests/folders/remove_every.rs covers it in a throwaway repository: attempts,
//! then the request, then the zone removed, a gone one as gone with its evidence, refs untouched and the set-aside
//! files finished (remove_every_orders_folders_preserves_refs_and_finishes_set_aside); git's refusal naming the
//! request, the attempts before it removed and set aside, the folders after it kept, and sweep_set_aside deleting
//! exactly the attempts set aside (remove_every_refusal_names_request_and_keeps_later_folders); an unreachable folder refused before anything moves
//! (remove_every_unreachable_is_preflighted_before_any_removal); and a worker killed mid-removal finished by a repeat
//! after oplog::recover (remove_every_recovers_after_real_worker_kill).

use std::path::PathBuf;

use gitio::Git;
use oplog::{new_op_id, unix_now, ApplyOutcome};

use super::listed_wuji_folders::listed_wuji_folders;
use super::order_every_folder::order_every_folder;
use super::remove_every_op::remove_every_op;
use super::Removed;
use crate::make::{failed_op_refusal, FolderError};
use crate::teardown::{apply_teardown_set_aside, name_set_aside, teardown_for, SetAside, Teardown};

/// Each folder removed with how it was found, in removal order, and the folders set aside.
type EveryRemoved = (Vec<(PathBuf, Removed)>, Vec<SetAside>);

/// Removes every folder git lists with a Wuji record: attempts first, then requests, then zones, each kind in list
/// order. Every folder's presence is read before anything moves: an Unreachable one is FolderUnreachable naming it,
/// with nothing changed. Then each folder goes by its own folder-remove op (remove_every_op, no ref moved): a present
/// one set aside, unless a nested repository or `modules` keeps it in place, a gone one's entry removed. Answers one
/// `(path, Removed)` per folder in removal order, and the folders set aside. The first failure returns as it is (git's
/// refusal as Git, its args naming the folder unless git gave none, as when it could not be run; MoveRefused naming
/// the folder and its changed paths; a Failed op as its refusal; a Repeated op as StepRefused naming the folder), with
/// the folders before it staying removed. It checks nothing itself and deletes no branch or ref. The caller holds the
/// folders lock and has run oplog::recover. Still under its locks, the caller deletes the set-aside files before it
/// deletes Wuji's state: on success finish_set_aside with the answered list, then sweep_set_aside(common); on failure
/// sweep_set_aside(common) alone, since the error carries no list. Every folder-remove op, the failing one's
/// included, has closed by then, unless the op log could not write its closing record: that op's intent stays open
/// and the sweep leaves its set-aside folder until oplog::recover closes it. So the sweep finds every folder this run
/// set aside under a closed op; the failing folder is not among them, since its refusal renamed it back and removed
/// its file, unless that rename back failed, which is Io naming the set-aside path (its file removed all the same).
pub fn remove_every_folder(git: &Git, actor: &str) -> Result<EveryRemoved, FolderError> {
    let common = git.common_dir().map_err(FolderError::Git)?;
    let teardowns = order_every_folder(listed_wuji_folders(git)?)
        .iter()
        .map(|(worktree, _)| teardown_for(git, worktree))
        .collect::<Result<Vec<Teardown>, FolderError>>()?;
    let mut removed = Vec::new();
    let mut aside = Vec::new();
    for teardown in teardowns {
        let path = teardown.path.clone();
        let found = teardown.gone.clone().map_or(Removed::Present, |evidence| Removed::Gone { evidence });
        let named = name_set_aside(vec![teardown]);
        let op = remove_every_op(new_op_id(), actor.to_string(), unix_now(), &path);
        match apply_teardown_set_aside(git, &common, &op, &[], &named)? {
            (ApplyOutcome::Done(_), set) => aside.extend(set),
            (ApplyOutcome::Failed(record), _) => {
                return Err(failed_op_refusal(&record).unwrap_or_else(|| FolderError::StepRefused {
                    why: format!("the folder-remove op for {} closed failed", path.display()),
                }))
            }
            // The op id in the key keeps this from happening; were it to, the folder was not removed by this run.
            (ApplyOutcome::Repeated(_), _) => {
                return Err(FolderError::StepRefused {
                    why: format!(
                        "{}: its folder-remove op {} was logged as done before, so its step did not run",
                        path.display(),
                        op.key
                    ),
                })
            }
        }
        removed.push((path, found));
    }
    Ok((removed, aside))
}
