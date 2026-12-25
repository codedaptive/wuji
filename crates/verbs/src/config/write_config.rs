use std::path::Path;

use wuji_api::FileSystem;

use super::{config_path, encode_config, Config, ConfigError};

pub fn write_config(fs: &dyn FileSystem, common: &Path, config: &Config) -> Result<(), ConfigError> {
    let path = config_path(common);
    let failed = |what: &Path, error: std::io::Error| ConfigError {
        reason: format!("cannot write {}: {error}", what.display()),
    };
    if let Some(dir) = path.parent() {
        fs.create_dir_all(dir).map_err(|e| failed(dir, e))?;
    }
    fs.write_whole_synced(&path, encode_config(config).as_bytes()).map_err(|e| failed(&path, e))
}
