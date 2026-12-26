use std::path::Path;

use wuji_api::FileSystem;

use crate::report::Report;

use super::{
    add_merge_pairs, config_path, config_refusal, missing_config_report, read_config, toml_refusal_text, Config,
    ConfigError,
};

pub fn load_config(
    fs: &dyn FileSystem,
    verb: &str,
    common: &Path,
    toml_path: &Path,
    toml_pairs: Option<Result<Vec<(String, String)>, String>>,
    defaults: Option<Config>,
) -> Result<Config, Report> {
    let mut config = read_config(fs, common)
        .map_err(|error| config_refusal(verb, &error, &config_path(common)))?
        .or(defaults)
        .ok_or_else(|| missing_config_report(verb, &config_path(common)))?;
    add_merge_pairs(&mut config, toml_pairs).map_err(|reason| {
        let error = ConfigError { reason: toml_refusal_text(toml_path, &reason) };
        config_refusal(verb, &error, toml_path)
    })?;
    Ok(config)
}
