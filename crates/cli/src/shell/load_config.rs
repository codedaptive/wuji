use std::path::Path;

use crate::config::{config_path, read_config, Config};
use crate::report::Report;

use super::{config_refusal, missing_config_report};

pub fn load_config(verb: &str, common: &Path) -> Result<Config, Report> {
    let path = config_path(common);
    match read_config(common) {
        Ok(Some(mut config)) => {
            crate::config::read_merge_toml(common, &mut config)
                .map_err(|e| config_refusal(verb, &e, &path.with_extension("toml")))?;
            Ok(config)
        }
        Ok(None) => Err(missing_config_report(verb, &path)),
        Err(error) => Err(config_refusal(verb, &error, &path)),
    }
}
