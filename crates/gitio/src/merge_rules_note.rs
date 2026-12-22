use crate::MergeRules;
use std::sync::PoisonError;

impl MergeRules {
    pub(crate) fn note(&self, line: String) {
        self.diagnostics.lock().unwrap_or_else(PoisonError::into_inner).insert(line);
    }
}
