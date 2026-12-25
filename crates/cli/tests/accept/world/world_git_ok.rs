use std::path::Path;

use super::World;

impl World {
    pub fn git_ok(&self, cwd: &Path, args: &[&str]) -> Result<String, String> {
        let ran = self.git(cwd, args);
        if ran.code != Some(0) {
            return Err(format!("git {}: {}", args.join(" "), ran.seen()));
        }
        Ok(ran.stdout)
    }
}
