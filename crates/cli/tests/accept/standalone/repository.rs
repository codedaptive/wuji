use std::fs;
use std::path::Path;

use crate::world::World;

pub fn repository(world: &World, work: &Path) -> Result<(), String> {
    let parent = work.parent().ok_or("repository has no parent")?;
    fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let name = work.to_str().ok_or("repository path is not UTF-8")?;
    for (cwd, args) in [
        (parent, vec!["init", "-q", "-b", "main", name]),
        (work, vec!["config", "user.name", "Accept Drive"]),
        (work, vec!["config", "user.email", "accept@example.invalid"]),
    ] {
        let ran = world.git(cwd, &args);
        if ran.code != Some(0) { return Err(format!("git {}: {}", args.join(" "), ran.seen())); }
    }
    for (folder, count) in [("edit/a", 20), ("edit/b", 20), ("deps", 100), ("other", 60)] {
        fs::create_dir_all(work.join(folder)).map_err(|e| e.to_string())?;
        for n in 0..count {
            fs::write(work.join(folder).join(format!("{n:03}.txt")), format!("{folder} {n}\n"))
                .map_err(|e| e.to_string())?;
        }
    }
    fs::write(work.join("root.txt"), "root\n").map_err(|e| e.to_string())?;
    for args in [&["add", "-A"][..], &["commit", "-qm", "base"], &["branch", "grand", "main"], &["switch", "--detach"]] {
        let ran = world.git(work, args);
        if ran.code != Some(0) { return Err(format!("git {}: {}", args.join(" "), ran.seen())); }
    }
    Ok(())
}
