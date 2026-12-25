use super::Prepared;
use std::path::PathBuf;

impl Prepared {
    pub fn kill_shim(&self) -> PathBuf { self.f.git.repo.join("rit3-kill-shim") }
}
