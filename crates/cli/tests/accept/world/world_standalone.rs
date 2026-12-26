#[cfg(unix)]
use std::fs;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

use super::standalone_git::standalone_git;
use super::standalone_path::standalone_path;
use super::{executable, world_bin_path, Scratch, World};

impl World {
    pub fn standalone() -> io::Result<World> {
        let scratch = Scratch::new()?;
        let root = scratch.path().to_path_buf();
        let tmp = Scratch::new()?;
        let entries: Vec<PathBuf> = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect();
        let git = standalone_git(&entries)?;
        let mut safe = standalone_path(&entries, executable);
        safe.insert(0, git_folder(&git, tmp.path())?);
        let safe = std::env::join_paths(safe).map_err(io::Error::other)?;
        let path = world_bin_path(World::ccwuji_bin(), &safe).map_err(io::Error::other)?;
        let mut world = World {
            work: root.join("work"), root, base: String::new(), path, tmp, scratch,
        };
        world.standalone_repository(&world.work).map_err(io::Error::other)?;
        let base = world.git(&world.work, &["rev-parse", "main"]);
        if base.code != Some(0) { return Err(io::Error::other(base.seen())); }
        world.base = base.stdout.trim().to_string();
        Ok(world)
    }
}

#[cfg(unix)]
fn git_folder(git: &Path, tmp: &Path) -> io::Result<PathBuf> {
    let folder = tmp.join("standalone-git");
    fs::create_dir(&folder)?;
    symlink(git, folder.join("git"))?;
    Ok(folder)
}

#[cfg(not(unix))]
fn git_folder(git: &Path, _tmp: &Path) -> io::Result<PathBuf> {
    git.parent().map(Path::to_path_buf)
        .ok_or_else(|| io::Error::other(format!("{} has no parent folder", git.display())))
}
