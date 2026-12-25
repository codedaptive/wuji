use std::path::Path;

use wuji_types::MergeRules;

use super::{with_receipts, Config};

impl Config {
    pub fn merge_rules(&self) -> MergeRules {
        let mut rules = self.merge.clone();
        with_receipts(self, |receipts| {
            rules.union_tables.retain(|path, _| !(receipts.0)(Path::new(path)));
        });
        rules
    }
}
