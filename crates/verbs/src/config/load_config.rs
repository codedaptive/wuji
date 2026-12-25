use std::path::Path;

use wuji_api::FileSystem;

use crate::report::Report;

use super::{add_merge_pairs, config_path, config_refusal, missing_config_report, read_config, Config, ConfigError};

pub fn load_config(
    fs: &dyn FileSystem,
    verb: &str,
    common: &Path,
    toml_path: &Path,
    toml_pairs: Option<Result<Vec<(String, String)>, String>>,
) -> Result<Config, Report> {
    match read_config(fs, common) {
        Ok(Some(mut config)) => {
            add_merge_pairs(&mut config, toml_pairs).map_err(|reason| {
                let error = ConfigError { reason: format!("{}: {reason}", toml_path.display()) };
                config_refusal(verb, &error, toml_path)
            })?;
            Ok(config)
        }
        Ok(None) => Err(missing_config_report(verb, &config_path(common))),
        Err(error) => Err(config_refusal(verb, &error, &config_path(common))),
    }
}
