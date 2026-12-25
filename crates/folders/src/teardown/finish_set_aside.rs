use wuji_api::FileSystem;

use super::delete_set_aside;
use wuji_types::{SetAside, SetAsideLeft};

pub fn finish_set_aside(fs: &dyn FileSystem, set_aside: &[SetAside]) -> Vec<SetAsideLeft> {
    set_aside
        .iter()
        .filter_map(|folder| {
            delete_set_aside(fs, &folder.path, &folder.file).err().map(|why| SetAsideLeft {
                path: folder.path.clone(),
                why,
            })
        })
        .collect()
}
