use std::path::Path;
use wuji_api::FileSystem;

use super::{presence_decision, read_root_answer};
use wuji_types::Presence;

pub(crate) fn presence_at(fs: &dyn FileSystem, root: &Path, record_volume: Option<u64>) -> Presence {
    presence_decision(root, &read_root_answer(fs, root), record_volume)
}
