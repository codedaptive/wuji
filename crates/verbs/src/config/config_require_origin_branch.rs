use crate::report::Report;

use super::{key_not_set_report, Config};

impl Config {
    pub fn require_origin_branch(&self, verb: &str) -> Result<&str, Report> {
        self.origin_branch.as_deref().ok_or_else(|| key_not_set_report(verb, "origin_branch", "--origin", "branch"))
    }
}
