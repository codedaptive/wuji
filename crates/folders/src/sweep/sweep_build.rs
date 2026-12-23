use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_types::FsEntryKind;

use super::{idle_folders, FolderAge, SweepBuildOutcome, DEFAULT_BUILD_DIR};
use crate::disk::{measure_folder, wuji_folders};
use crate::make::FolderError;

pub fn sweep_build<G: GitRepo + GitFolder + ?Sized>(git: &G, fs: &dyn FileSystem, now: u64, idle_days: u64) -> Result<SweepBuildOutcome, FolderError> {
    let mut measured = Vec::new();
    for (path, _, _) in wuji_folders(git, fs, false)? {
        let measure = measure_folder(fs, &path)?;
        measured.push((path, measure));
    }
    let ages: Vec<FolderAge> =
        measured.iter().map(|(path, m)| FolderAge { path: path.clone(), newest: m.newest }).collect();
    let idle = idle_folders(&ages, now, idle_days);
    let mut outcome = SweepBuildOutcome { removed: Vec::new(), freed_bytes: 0 };
    for (folder, measure) in measured.iter().filter(|(path, _)| idle.contains(path)) {
        let build = folder.join(DEFAULT_BUILD_DIR);
        match fs.entry(&build) {
            Ok(Some(facts)) if facts.kind == FsEntryKind::Folder => {}
            Ok(_) => continue,
            Err(source) => return Err(FolderError::Io { path: build, source }),
        }
        if !fs.remove_tree(&build).map_err(|source| FolderError::Io { path: build.clone(), source })? {
            continue;
        }
        outcome.freed_bytes = outcome.freed_bytes.saturating_add(measure.build);
        outcome.removed.push(build);
    }
    Ok(outcome)
}
