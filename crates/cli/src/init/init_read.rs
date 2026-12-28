use std::collections::{BTreeMap, BTreeSet};

use verbs::config::ZoneConfig;

#[derive(Default)]
pub(crate) struct InitRead {
    pub(crate) once: BTreeMap<String, String>,
    pub(crate) zones: BTreeMap<String, ZoneConfig>,
    pub(crate) root_files: Vec<String>,
    pub(crate) build_dirs: Vec<String>,
    pub(crate) formatter: Vec<String>,
    pub(crate) lists: BTreeMap<String, Vec<String>>,
    pub(crate) nones: BTreeSet<String>,
    pub(crate) moot: BTreeSet<String>,
    pub(crate) replace: bool,
}
