use crate::report::Report;

use super::{key_not_set_report, Config};

impl Config {
    pub fn require_remote(&self, verb: &str) -> Result<&str, Report> {
        self.remote.as_deref().ok_or_else(|| key_not_set_report(verb, "remote", "--remote", "name"))
    }
}
