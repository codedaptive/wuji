use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Default)]
pub(crate) struct TestFiles {
    pub(super) files: Mutex<BTreeMap<PathBuf, Vec<u8>>>,
    pub(super) dirs: Mutex<BTreeSet<PathBuf>>,
    pub(super) links: Mutex<BTreeMap<PathBuf, PathBuf>>,
    pub(super) clock: Mutex<u64>,
    pub(super) stamps: Mutex<BTreeMap<PathBuf, u64>>,
    pub(super) marks: Mutex<BTreeSet<PathBuf>>,
    pub(super) unreadable: Mutex<BTreeSet<PathBuf>>,
}
