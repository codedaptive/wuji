use std::path::Path;

use ccutillib::config_file::ConfigFile;

pub fn merge_config_file(common: &Path) -> ConfigFile {
    let Ok(file) = ConfigFile::new(common, "wuji") else {
        unreachable!("wuji is a portable file stem");
    };
    file
}
