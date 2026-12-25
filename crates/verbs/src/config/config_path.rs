use std::path::{Path, PathBuf};

pub fn config_path(common: &Path) -> PathBuf {
    common.join("wuji").join("config.json")
}
