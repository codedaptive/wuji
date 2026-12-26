use super::{guards::Guards, is_folder::is_folder};
use std::io;
use std::path::Path;
use wuji_types::{
    ancestor_refusal, build_dir_outcome, clone_folder_not_opened, clone_holder_not_made, clonefile_refused,
    BuildDirClone,
};

impl Guards<'_> {
    pub(super) fn copy_tree(&mut self, parent: &Path, folder: &Path, dir: &str) -> BuildDirClone {
        let validation = build_dir_outcome(dir, false, false, true, None::<fn() -> Result<(), String>>);
        if matches!(validation, BuildDirClone::Refused { .. }) {
            return validation;
        }
        let links = &self.links;
        let ancestor = |root: &Path| {
            Path::new(dir).ancestors().skip(1).find(|part| {
                let path = root.join(part);
                !part.as_os_str().is_empty() && links.contains_key(&path) && !self.beneath_unreadable(&path)
            })
        };
        if let Some(answer) = ancestor_refusal(dir, ancestor(parent), ancestor(folder)) {
            return answer;
        }
        let source = parent.join(dir);
        let dest = folder.join(dir);
        let holder = dest.parent().unwrap_or(folder);
        let marked = holder.ancestors().filter(|path| self.unreadable.contains(*path)).last().map(Path::to_path_buf);
        let hidden = self.beneath_unreadable(&source);
        let linked = !hidden && links.contains_key(&source);
        let dest_exists = marked.is_none()
            && (is_folder(self, &dest) || self.files.contains_key(&dest) || links.contains_key(&dest));
        let source_exists = !hidden && (is_folder(self, &source) || self.files.contains_key(&source));
        let unreadable = self.unreadable.contains(&source);
        let copy = source_exists.then_some(|| {
            refuse_marks(marked.as_deref(), unreadable, folder, holder)?;
            self.parents(&dest).map_err(|error| error.to_string())?;
            let folders: Vec<_> = self.dirs.iter().filter_map(|path| path.strip_prefix(&source).ok())
                .map(|relative| dest.join(relative)).collect();
            self.dirs.extend(folders);
            let copies: Vec<_> = self.files.iter().filter_map(|(path, bytes)| {
                Some((dest.join(path.strip_prefix(&source).ok()?), bytes.clone()))
            }).collect();
            for (path, bytes) in copies {
                self.stamp(&path);
                self.files.insert(path, bytes);
            }
            Ok(())
        });
        build_dir_outcome(dir, linked, dest_exists, true, copy)
    }
}

fn refuse_marks(marked: Option<&Path>, unreadable: bool, folder: &Path, holder: &Path) -> Result<(), String> {
    let denied = io::Error::from_raw_os_error(13);
    match marked {
        Some(marked) if folder.starts_with(marked) => Err(clone_folder_not_opened(folder, denied)),
        Some(marked) if marked == holder => Err(clonefile_refused(denied)),
        Some(_) => Err(clone_holder_not_made(holder, denied)),
        None if unreadable => Err(clonefile_refused(denied)),
        None => Ok(()),
    }
}
