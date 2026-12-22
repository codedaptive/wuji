use std::path::{Path, PathBuf};

pub fn oplog_path(common: &Path) -> PathBuf {
    common.join("wuji").join("oplog.jsonl")
}
