use crate::MergeRules;

impl MergeRules {
    pub fn diagnostics(&self) -> Vec<String> {
        self.diagnostics.lock().unwrap().iter().cloned().collect()
    }
}
