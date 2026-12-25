use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::MutexGuard;

pub(super) struct Guards<'a> {
    pub files: MutexGuard<'a, BTreeMap<PathBuf, Vec<u8>>>,
    pub dirs: MutexGuard<'a, BTreeSet<PathBuf>>,
    pub links: MutexGuard<'a, BTreeMap<PathBuf, PathBuf>>,
    pub clock: MutexGuard<'a, u64>,
    pub stamps: MutexGuard<'a, BTreeMap<PathBuf, u64>>,
    pub marks: MutexGuard<'a, BTreeSet<PathBuf>>,
    pub unreadable: MutexGuard<'a, BTreeSet<PathBuf>>,
}
