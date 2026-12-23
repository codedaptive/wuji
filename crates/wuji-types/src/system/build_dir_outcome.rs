use std::path::{Component, Path};

use super::BuildDirClone;

pub fn build_dir_outcome(
    dir: &str,
    parent_is_symlink: bool,
    in_folder: bool,
    copies: bool,
    clone: Option<impl FnOnce() -> Result<(), String>>,
) -> BuildDirClone {
    let dir = dir.to_string();
    let path = Path::new(&dir);
    let plain = path.components().next().is_some()
        && path.components().all(|c| matches!(c, Component::Normal(_)));
    if !plain {
        let why = format!("build dir \"{dir}\" is not a relative path inside the folder");
        return BuildDirClone::Refused { dir, why };
    }
    if parent_is_symlink {
        let why = format!("the parent's build dir \"{dir}\" is a symlink; a clone would point into the parent");
        return BuildDirClone::Refused { dir, why };
    }
    let Some(clone) = clone else {
        return BuildDirClone::Absent { dir };
    };
    if in_folder {
        return BuildDirClone::Kept { dir };
    }
    match clone() {
        Ok(()) if copies => BuildDirClone::Copied { dir },
        Ok(()) => BuildDirClone::Shared { dir },
        Err(why) => BuildDirClone::Refused { dir, why },
    }
}
