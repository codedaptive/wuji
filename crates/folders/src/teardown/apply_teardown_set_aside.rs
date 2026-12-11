//! apply_teardown_set_aside: one op that tears folders down, setting present ones aside, and moves its refs, in the
//! teardown's fixed, journalled order.
//! No unit test: it runs git and appends to the op log. Covered by the removal, sweep, attempts and set-aside ZITs in
//! tests/folders/, and the remove_every ZITs in tests/folders/remove_every.rs.

use std::path::Path;

use gitio::Git;
use oplog::{ApplyOutcome, Op, ProtectedRef};

use super::{apply_teardown_with, tear_down_folders, SetAside, Teardown};
use crate::make::FolderError;

/// Runs `op` through oplog::apply_protected_with_step on `common` with `protected`, in the teardown's order
/// (SPEC-folders WO-folders-8 "The teardown's order"): the op's intent is written with teardown_values(`folders`)
/// (each folder present or gone, a gone one's evidence, and a present one's set-aside path), which its closing record
/// carries too; its step is tear_down_folders with the op's id and key (a named, present folder set aside and its
/// entry removed; any other removed in place, its lock file off first and back on git's refusal); the refs move in
/// the op's transaction; the op closes. Answers the outcome as oplog gives it, with the folders set aside, whose files
/// the caller deletes with finish_set_aside once the op has closed (after its locks, or under them for uninit). An
/// op whose key is already Done answers Repeated, runs no step and sets nothing aside. A failing step closes the
/// intent as refused by its step, moves no ref, and returns the step's own error (Git, Io, or whatever it refused
/// with); any other op log refusal is Oplog.
pub(crate) fn apply_teardown_set_aside(
    git: &Git,
    common: &Path,
    op: &Op,
    protected: &[ProtectedRef],
    folders: &[Teardown],
) -> Result<(ApplyOutcome, Vec<SetAside>), FolderError> {
    apply_teardown_with(git, common, op, protected, folders, &tear_down_folders)
}
