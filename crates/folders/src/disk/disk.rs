use wuji_api::{FileSystem, GitFolder, GitHistory, GitObjects, GitRefs, GitRepo};
use wuji_types::ProtectedRef;

use super::{
    measure_folder, ref_sweep_bytes, refs_by_namespace, sweep_figure, wuji_folders, DiskReport,
    FolderDisk, SkipKind, SkippedFolder,
};
use crate::make::FolderError;
use crate::presence::{presence_at, Presence};
use crate::sweep::{idle_folders, FolderAge};

pub fn disk<G: ?Sized + GitRepo + GitRefs + GitFolder + GitHistory + GitObjects>(
    git: &G,
    fs: &dyn FileSystem,
    now: u64,
    idle_days: u64,
    zones: &[String],
    extra_refs: &[String],
    protected: &[ProtectedRef],
) -> Result<DiskReport, FolderError> {
    let mut folders = Vec::new();
    let mut skipped = Vec::new();
    let mut unsweepable = Vec::new();
    for (path, read, prunable) in wuji_folders(git, fs, true)? {
        if let Some(kind) = skip_kind(presence_at(fs, &path, read.volume)) {
            skipped.push(SkippedFolder { path, record: read.record, kind });
            continue;
        }
        if prunable {
            unsweepable.push(path.clone());
        }
        match measure_folder(fs, &path) {
            Ok(measure) => folders.push(FolderDisk {
                path,
                record: read.record,
                volume: read.volume,
                files_bytes: measure.files,
                build_bytes: measure.build,
                newest: measure.newest,
            }),
            Err(FolderError::Io { source, .. }) => {
                let kind = skip_kind(presence_at(fs, &path, read.volume))
                    .unwrap_or_else(|| SkipKind::Unreadable { why: source.to_string() });
                skipped.push(SkippedFolder { path, record: read.record, kind });
            }
            Err(error) => return Err(error),
        }
    }
    let objects = git.common_dir().map_err(FolderError::Git)?.join("objects");
    let store_bytes = fs.measure_tree(&objects, &[])
        .map_err(|source| FolderError::Io { path: objects, source })?.bytes;
    let refs = git.list_refs("refs/").map_err(FolderError::Git)?;
    let ages: Vec<FolderAge> = folders.iter()
        .filter(|f| !unsweepable.contains(&f.path))
        .map(|f| FolderAge { path: f.path.clone(), newest: f.newest })
        .collect();
    let idle = idle_folders(&ages, now, idle_days);
    let (swept_refs, refs_bytes) = ref_sweep_bytes(git, &refs, zones, extra_refs, protected)?;
    let sweep = sweep_figure(&folders, &idle, idle_days, swept_refs, refs_bytes);
    Ok(DiskReport {
        folders,
        skipped,
        store_bytes,
        refs: refs_by_namespace(&refs),
        sweep,
    })
}

fn skip_kind(presence: Presence) -> Option<SkipKind> {
    match presence {
        Presence::Present => None,
        Presence::Gone { evidence } => Some(SkipKind::Gone { evidence }),
        Presence::Unreachable { why } => Some(SkipKind::Unreachable { why }),
    }
}
