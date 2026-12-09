//! name_set_aside: the names a teardown sets its present folders aside under, chosen before its intent
//! (SPEC-folders WO-folders-8 "Set aside").
//! No unit test: each name is oplog::new_op_id, which reads the clock. The set-aside ZITs in tests/folders/ cover
//! the folders named and set aside.

use oplog::new_op_id;

use super::Teardown;

/// `folders` with each present one (gone None) named for setting aside by a fresh oplog::new_op_id, unique to this
/// teardown; gone ones as they are. The caller names them before apply_teardown_set_aside or apply_drop, so the
/// intent's values carry each set-aside path.
pub(crate) fn name_set_aside(folders: Vec<Teardown>) -> Vec<Teardown> {
    folders
        .into_iter()
        .map(|folder| match folder.gone {
            None => Teardown {
                set_aside: Some(new_op_id()),
                ..folder
            },
            Some(_) => folder,
        })
        .collect()
}
