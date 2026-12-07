//! folder_presence: a listed worktree's presence, decided against the volume its Wuji record names.
//! No unit test: it reads the record and the filesystem. The rule is covered by presence_decision_tests, the wiring
//! by the ZITs in tests/folders/presence.rs.

use gitio::{Git, Worktree};

use super::{presence_at, Presence};
use crate::make::{read_record_and_partners, FolderError};

/// The presence of `worktree`, an entry git lists (SPEC-folders WO-folders-8 "Three answers"). The spec's form takes
/// git, which is not asked: the record is read from the entry's admin folder, which is there whether or not the
/// folder is, and its root is then asked with the volume the record names: Present, Gone with the evidence, or
/// Unreachable with why (a record with no volume is never Gone). An entry with no admin folder (the main working
/// copy) is NotAFolder, as is one whose admin folder holds no Wuji record; a record that cannot be read is Io, and
/// one that is not a record is Record, both naming the file.
pub fn folder_presence(_git: &Git, worktree: &Worktree) -> Result<Presence, FolderError> {
    let not_a_folder = |reason: &str| FolderError::NotAFolder {
        path: worktree.path.clone(),
        reason: reason.to_string(),
    };
    let Some(admin_dir) = &worktree.admin_dir else {
        return Err(not_a_folder("git keeps no admin folder for it, so it is not a Wuji folder"));
    };
    let Some((_, volume, _)) = read_record_and_partners(admin_dir)? else {
        return Err(not_a_folder("a worktree with no Wuji folder record"));
    };
    Ok(presence_at(&worktree.path, volume))
}
