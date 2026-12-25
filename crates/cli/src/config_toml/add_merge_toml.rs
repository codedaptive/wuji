use std::path::Path;

use verbs::config::{add_merge_pairs, config_path, Config, ConfigError};

use super::read_merge_toml;

pub fn add_merge_toml(config: &mut Config, common: &Path) -> Result<(), ConfigError> {
    add_merge_pairs(config, read_merge_toml(common)).map_err(|reason| ConfigError {
        reason: format!("{}: {reason}", config_path(common).with_extension("toml").display()),
    })
}
