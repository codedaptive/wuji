use crate::report::Report;

use super::{key_not_set_report, Config};

impl Config {
    pub fn require_integration_branch(&self, verb: &str) -> Result<&str, Report> {
        self.integration_branch.as_deref().ok_or_else(|| key_not_set_report(verb, "integration_branch", "--integration", "branch"))
    }
}
