use crate::Git;
use wuji_types::MergeRules;

impl Git {
    pub fn with_merge_rules(mut self, rules: MergeRules) -> Self {
        self.merge = rules;
        self
    }
}
