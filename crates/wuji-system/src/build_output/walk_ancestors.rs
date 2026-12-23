use std::ffi::OsStr;
use std::io;
use std::path::{Component, Path, PathBuf};

use super::{AncestorWalk, DirFd, Entry};

pub(crate) fn walk_ancestors(root: &DirFd, dir: &str, make_missing: bool) -> AncestorWalk {
    let mut at = match root.try_clone() {
        Ok(fd) => fd,
        Err(why) => return AncestorWalk::Failed(why),
    };
    let holder = Path::new(dir).parent();
    let mut prefix = PathBuf::new();
    for component in holder.into_iter().flat_map(Path::components) {
        let Component::Normal(name) = component else {
            return AncestorWalk::Missing;
        };
        prefix.push(name);
        let is_holder = holder == Some(prefix.as_path());
        at = match at.entry(name) {
            Entry::Dir(fd) => fd,
            Entry::Symlink => return AncestorWalk::Symlink(prefix),
            Entry::Missing if make_missing => match make_and_open(&at, name, &prefix, is_holder) {
                Ok(fd) => fd,
                Err(end) => return end,
            },
            found if make_missing => return in_the_way(found, is_holder),
            _ => return AncestorWalk::Missing,
        };
    }
    AncestorWalk::Reached(at)
}

fn make_and_open(at: &DirFd, name: &OsStr, prefix: &Path, is_holder: bool) -> Result<DirFd, AncestorWalk> {
    at.make_dir(name).map_err(AncestorWalk::Failed)?;
    match at.entry(name) {
        Entry::Dir(fd) => Ok(fd),
        Entry::Symlink => Err(AncestorWalk::Symlink(prefix.to_path_buf())),
        Entry::Missing => Err(AncestorWalk::Failed(format!("\"{}\" was gone again once made", prefix.display()))),
        found => Err(in_the_way(found, is_holder)),
    }
}

fn in_the_way(found: Entry, is_holder: bool) -> AncestorWalk {
    let (holder_is_file, further_up_is_file) = if cfg!(windows) { (183, 3) } else { (17, 20) };
    match found {
        Entry::Other(why) if is_holder => AncestorWalk::Unopened(why),
        Entry::Other(why) | Entry::Unseen(why) => AncestorWalk::Failed(why),
        _ => AncestorWalk::Failed(
            io::Error::from_raw_os_error(if is_holder { holder_is_file } else { further_up_is_file }).to_string(),
        ),
    }
}
