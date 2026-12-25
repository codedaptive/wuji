use std::fs;
use std::path::Path;

use super::World;

impl World {
    pub fn repository(&self, work: &Path, files: &[(String, String)]) -> Result<(), String> {
        let parent = work.parent().ok_or("repository has no parent")?;
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        let name = work.to_str().ok_or("repository path is not UTF-8")?;
        let git = |cwd: &Path, args: &[&str]| {
            let ran = self.git(cwd, args);
            if ran.code == Some(0) { Ok(()) } else { Err(format!("git {}: {}", args.join(" "), ran.seen())) }
        };
        git(parent, &["init", "-q", "-b", "main", name])?;
        git(work, &["config", "user.name", "Accept Drive"])?;
        git(work, &["config", "user.email", "accept@example.invalid"])?;
        for (path, content) in files {
            let file = work.join(path);
            fs::create_dir_all(file.parent().ok_or("file has no parent")?).map_err(|e| e.to_string())?;
            fs::write(file, content).map_err(|e| e.to_string())?;
        }
        git(work, &["add", "-A"])?;
        git(work, &["commit", "-qm", "base"])
    }
}
