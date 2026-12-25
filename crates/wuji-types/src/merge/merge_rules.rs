use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
pub struct MergeRules {
    pub union_tables: BTreeMap<String, String>,
    pub(crate) diagnostics: Arc<Mutex<BTreeSet<String>>>,
}

impl PartialEq for MergeRules {
    fn eq(&self, other: &Self) -> bool {
        self.union_tables == other.union_tables
    }
}
impl Eq for MergeRules {}
