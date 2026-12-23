use std::path::Path;
use wuji_api::FileSystem;

use super::WalkAnswer;

pub(crate) fn walk_up(fs: &dyn FileSystem, root: &Path) -> WalkAnswer {
    for ancestor in root.ancestors().skip(1).take_while(|a| !a.as_os_str().is_empty()) {
        let failed = |e: std::io::Error| WalkAnswer::Failed {
            path: ancestor.to_path_buf(),
            why: e.to_string(),
        };
        match fs.entry(ancestor) {
            Ok(None) => continue,
            Err(e) => return failed(e),
            Ok(Some(_)) => return match fs.volume_of(ancestor) {
                Ok(volume) => WalkAnswer::Ancestor { path: ancestor.to_path_buf(), volume },
                Err(e) => failed(e),
            },
        }
    }
    WalkAnswer::NoAncestor
}
