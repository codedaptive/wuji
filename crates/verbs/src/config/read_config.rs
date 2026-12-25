use std::path::Path;

use wuji_api::FileSystem;

use super::{config_path, decode_config, Config, ConfigError};

pub fn read_config(fs: &dyn FileSystem, common: &Path) -> Result<Option<Config>, ConfigError> {
    let path = config_path(common);
    let unreadable = |why: String| ConfigError { reason: format!("cannot read {}: {why}", path.display()) };
    let Some(bytes) = fs.read(&path).map_err(|error| unreadable(error.to_string()))? else {
        return Ok(None);
    };
    let text = String::from_utf8(bytes).map_err(|_| unreadable("stream did not contain valid UTF-8".to_string()))?;
    decode_config(&text)
        .map(Some)
        .map_err(|error| ConfigError { reason: format!("{} is not a Wuji config: {}", path.display(), error.reason) })
}
