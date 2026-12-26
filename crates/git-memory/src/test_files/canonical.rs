use super::guards::Guards;
use std::io;
use std::path::{Component, Path, PathBuf};

impl Guards<'_> {
    pub(super) fn canonical(&self, path: &Path) -> io::Result<PathBuf> {
        let mut pending = path.to_owned();
        'resolve: for _ in 0..=32 {
            let mut resolved = PathBuf::new();
            let mut parts = pending.components();
            while let Some(part) = parts.next() {
                match part {
                    Component::CurDir => continue,
                    Component::ParentDir => { resolved.pop(); }
                    Component::Prefix(_) => {
                        resolved.push(part);
                        continue;
                    }
                    Component::RootDir => resolved.push(part),
                    Component::Normal(name) => {
                        resolved.push(name);
                        if self.beneath_unreadable(&resolved) {
                            return Err(io::ErrorKind::PermissionDenied.into());
                        }
                        if let Some(target) = self.links.get(&resolved) {
                            resolved.pop();
                            pending = resolved.join(target).join(parts.as_path());
                            continue 'resolve;
                        }
                    }
                }
                self.check_component(&resolved, parts.as_path())?;
            }
            return Ok(resolved);
        }
        Err(io::ErrorKind::NotFound.into())
    }

    fn check_component(&self, path: &Path, remaining: &Path) -> io::Result<()> {
        if self.dirs.contains(path) {
            return Ok(());
        }
        if remaining.as_os_str().is_empty() && self.files.contains_key(path) {
            return Ok(());
        }
        Err(io::ErrorKind::NotFound.into())
    }
}
