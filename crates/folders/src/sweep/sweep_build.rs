use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_types::{DEFAULT_BUILD_DIR, FolderError, FsEntryKind, Presence, SweepBuildOutcome};

use super::{idle_folders, FolderAge};
use crate::disk::{measure_folder, wuji_checkouts, wuji_folders};
use crate::presence::presence_at;

pub fn sweep_build<G: GitRepo + GitFolder + ?Sized>(git: &G, fs: &dyn FileSystem, now: u64, idle_days: u64) -> Result<SweepBuildOutcome, FolderError> {
    let mut measured = Vec::new();
    let mut unreadable = Vec::new();
    let folders = wuji_folders(git, fs, false)?.into_iter().map(|(path, read, _)| (path, read.volume));
    let checkouts = wuji_checkouts(git, fs, false)?.into_iter().map(|(path, read, _)| (path, read.volume));
    for (path, volume) in folders.chain(checkouts) {
        if presence_at(fs, &path, volume) != Presence::Present {
            continue;
        }
        match measure_folder(fs, &path) {
            Ok(measure) => measured.push((path, measure)),
            Err(FolderError::Io { source, .. }) => unreadable.push((path, source.to_string())),
            Err(error) => return Err(error),
        }
    }
    let ages: Vec<FolderAge> =
        measured.iter().map(|(path, m)| FolderAge { path: path.clone(), newest: m.newest }).collect();
    let idle = idle_folders(&ages, now, idle_days);
    let mut outcome = SweepBuildOutcome { removed: Vec::new(), freed_bytes: 0, unreadable };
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
