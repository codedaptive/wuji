use crate::{Answer, Method, Node, RunCall};
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, ErrorKind};
use std::path::PathBuf;

#[derive(Default)]
pub(crate) struct State {
    pub tree: BTreeMap<PathBuf, Node>,
    pub volumes: BTreeMap<PathBuf, u64>,
    pub free: BTreeMap<u64, u64>,
    pub answers: BTreeMap<PathBuf, Answer>,
    pub calls: Vec<RunCall>,
    pub unbounded_calls: Vec<crate::UnboundedCall>,
    pub failures: BTreeMap<Method, (usize, io::Error)>,
    pub entry_failures: BTreeMap<PathBuf, ErrorKind>,
    pub listing_refused: BTreeSet<PathBuf>,
    pub vanish: BTreeSet<PathBuf>,
    pub vanish_before_read: BTreeMap<PathBuf, usize>,
    pub vanish_after_list: BTreeSet<PathBuf>,
}
