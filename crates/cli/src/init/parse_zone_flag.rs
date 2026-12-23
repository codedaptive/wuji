use std::collections::BTreeMap;

use crate::config::ZoneConfig;

pub(crate) fn parse_zone_flag(
    zones: &mut BTreeMap<String, ZoneConfig>,
    value: &str,
    label: &str,
) -> Result<(), String> {
    let Some((zone, paths)) = value.split_once('=') else {
        return Err(format!("{label} needs <zone>=[<path>[,<path>...]], not {value:?}"));
    };
    if zone.is_empty() {
        return Err(format!("{label} {value:?} has no zone name"));
    }
    if zones.contains_key(zone) {
        return Err(format!("{label} {zone:?} is given twice"));
    }
    let paths = match paths {
        "" => Vec::new(),
        listed => listed.split(',').map(str::to_string).collect::<Vec<_>>(),
    };
    if paths.iter().any(String::is_empty) {
        return Err(format!("{label} {zone:?} has an empty path"));
    }
    zones.insert(zone.to_string(), ZoneConfig { paths });
    Ok(())
}
