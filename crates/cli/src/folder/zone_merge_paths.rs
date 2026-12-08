//! The sparse paths of a zone folder on a partner merge: its zone's paths and each partner zone's, from the config.

use super::request_folder_paths;
use crate::config::Config;

/// The zone's paths, then each of `partners`' paths in the order given, then the root files, a path given more than
/// once kept at its first place only (request_folder_paths' rule); with no partners it is zone_folder_paths' answer.
/// Err names the first of `zone` and `partners`, in that order, that is not in `config.zones`.
pub fn zone_merge_paths(config: &Config, zone: &str, partners: &[String]) -> Result<Vec<String>, String> {
    let mut paths = Vec::new();
    for name in std::iter::once(zone).chain(partners.iter().map(String::as_str)) {
        let entry = config.zones.get(name).ok_or_else(|| name.to_string())?;
        paths.extend(entry.paths.iter().cloned());
    }
    Ok(request_folder_paths(&paths, config))
}
