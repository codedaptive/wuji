use std::path::Path;

use verbs::config::{config_path, read_config, Config};
use verbs::report::Report;
use wuji_system::System;

use crate::config_toml::add_merge_toml;

use super::{config_refusal, missing_config_report};

pub fn load_config(verb: &str, common: &Path) -> Result<Config, Report> {
    let path = config_path(common);
    match read_config(&System, common) {
        Ok(Some(mut config)) => {
            add_merge_toml(&mut config, common)
                .map_err(|error| config_refusal(verb, &error, &path.with_extension("toml")))?;
            Ok(config)
        }
        Ok(None) => Err(missing_config_report(verb, &path)),
        Err(error) => Err(config_refusal(verb, &error, &path)),
    }
}
