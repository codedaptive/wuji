//! Teardown: one folder a teardown removes, and what shows it is there or gone.
//! A bare type; teardown_values_tests exercises it as the op's values.

use std::path::PathBuf;

use crate::presence::GoneEvidence;

/// One folder a teardown removes: `path` as git lists it, its admin folder under `<common>/worktrees/` (where its
/// lock file is, whether or not the folder is there), the evidence when it is gone (None: present), and the name
/// unique to this teardown that a present folder is set aside under (None: gone, or a teardown that removes it in
/// place; SPEC-folders WO-folders-8 "Set aside").
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Teardown {
    pub(crate) path: PathBuf,
    pub(crate) admin_dir: PathBuf,
    pub(crate) gone: Option<GoneEvidence>,
    pub(crate) set_aside: Option<String>,
}
