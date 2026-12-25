use std::io;
use std::path::Path;

use super::{world_bin_path, Scratch, World};

impl World {
    pub fn new() -> io::Result<World> {
        let scratch = Scratch::new()?;
        let root = scratch.path().to_path_buf();
        let tmp = Scratch::new()?;
        let drive_path = std::env::var_os("PATH").unwrap_or_default();
        let path = world_bin_path(World::ccwuji_bin(), &drive_path).map_err(io::Error::other)?;
        let mut world = World {
            work: root.join("work"), origin: root.join("origin.git"), other: root.join("other"),
            root, base: String::new(), path, tmp, scratch,
        };
        let files = [("Cargo.toml", "[workspace]\n"), ("src/a/a.txt", "a\n"), ("src/b/b.txt", "b\n")]
            .map(|(name, content)| (name.to_string(), content.to_string()));
        world.repository(&world.work, &files).map_err(io::Error::other)?;
        let (origin, other) = (text(&world.origin)?, text(&world.other)?);
        let git = |cwd: &Path, args: &[&str]| {
            let ran = world.git(cwd, args);
            if ran.code == Some(0) {
                return Ok(ran.stdout);
            }
            Err(io::Error::other(format!("git {} in {}: {}", args.join(" "), cwd.display(), ran.seen())))
        };
        git(&world.root, &["init", "-q", "--bare", "-b", "main", origin])?;
        git(&world.work, &["remote", "add", "origin", origin])?;
        git(&world.work, &["push", "-q", "origin", "main"])?;
        git(&world.work, &["branch", "integration", "main"])?;
        git(&world.work, &["fetch", "-q", "origin"])?;
        git(&world.work, &["checkout", "-q", "--detach"])?;
        git(&world.root, &["clone", "-q", origin, other])?;
        git(&world.other, &["config", "user.name", "Accept Drive"])?;
        git(&world.other, &["config", "user.email", "accept@example.invalid"])?;
        world.base = git(&world.work, &["rev-parse", "HEAD"])?.trim().to_string();
        Ok(world)
    }
}

fn text(path: &Path) -> io::Result<&str> {
    path.to_str().ok_or_else(|| io::Error::other(format!("not UTF-8: {}", path.display())))
}
