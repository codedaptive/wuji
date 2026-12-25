use std::path::Path;

use super::World;

impl World {
    pub fn standalone_repository(&self, work: &Path) -> Result<(), String> {
        let mut files: Vec<(String, String)> = [("edit/a", 20), ("edit/b", 20), ("deps", 100), ("other", 59)]
            .into_iter()
            .flat_map(|(folder, count)| {
                (0..count).map(move |n| (format!("{folder}/{n:03}.txt"), format!("{folder} {n}\n")))
            })
            .collect();
        files.push(("root.txt".to_string(), "root\n".to_string()));
        self.repository(work, &files)?;
        for args in [&["branch", "grand", "main"][..], &["switch", "--detach"]] {
            let ran = self.git(work, args);
            if ran.code != Some(0) { return Err(format!("git {}: {}", args.join(" "), ran.seen())); }
        }
        Ok(())
    }
}
