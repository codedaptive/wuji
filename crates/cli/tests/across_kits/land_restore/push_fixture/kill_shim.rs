use super::Prepared;
use std::path::PathBuf;
use wuji_api::GitRepo;

impl Prepared {
    pub fn kill_shim(&self) -> PathBuf { self.f.git.repo().join("rit3-kill-shim") }
}
