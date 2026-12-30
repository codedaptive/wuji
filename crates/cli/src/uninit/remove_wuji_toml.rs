use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use verbs::report::Report;

use super::{uninit_left_report, uninit_steps_lines, UninitRemoval};
use crate::config_toml::merge_config_file;

pub(super) fn remove_wuji_toml(common: &Path, removal: Option<&UninitRemoval>) -> Result<(), Report> {
    let file = merge_config_file(common);
    match fs::remove_file(file.path()) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(_) => Err(uninit_left_report(
            removal.map(|steps| uninit_steps_lines(steps, "")).unwrap_or_default(),
            &[file.path().to_owned()],
        )),
    }
}
