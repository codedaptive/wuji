#[cfg(unix)]
use std::fs;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::symlink;
#[cfg(unix)]
use std::path::PathBuf;

use super::World;
#[cfg(unix)]
use super::{executable, world_bin_path, Scratch};
#[cfg(unix)]
use super::standalone_path::standalone_path;

impl World {
    #[cfg(unix)]
    pub fn standalone() -> io::Result<World> {
        let scratch = Scratch::new()?;
        let root = scratch.path().to_path_buf();
        let tmp = Scratch::new()?;
        let entries: Vec<PathBuf> = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).collect();
        let git = entries.iter().find(|entry| executable(entry, "git"))
            .ok_or_else(|| io::Error::other("git is not on PATH"))?.join("git");
        let git_dir = tmp.path().join("standalone-git");
        fs::create_dir(&git_dir)?;
        symlink(fs::canonicalize(git)?, git_dir.join("git"))?;
        let mut safe = standalone_path(&entries, executable);
        safe.insert(0, git_dir);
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

    #[cfg(not(unix))]
    pub fn standalone() -> io::Result<World> {
        Err(io::Error::new(io::ErrorKind::Unsupported, "the standalone world links git by a Unix symlink: Unix only"))
    }
}
