use super::{ZoneSetArgs, ZoneSetChange, ZoneSetDecision};
use crate::config::{Config, ZoneConfig};

pub fn decide_zone_set(config: &Config, args: &ZoneSetArgs) -> ZoneSetDecision {
    let added = !config.zones.contains_key(&args.zone);
    if added && !args.add {
        return ZoneSetDecision::Unknown;
    }
    if added && !wuji_types::zone_is_valid(&args.zone) {
        return ZoneSetDecision::BadName;
    }
    let mut updated = config.clone();
    let old = updated.zones.insert(args.zone.clone(), ZoneConfig { paths: args.paths.clone() });
    let change = ZoneSetChange {
        zone: args.zone.clone(),
        added,
        old_paths: old.map(|entry| entry.paths),
        new_paths: args.paths.clone(),
        root_files: args.root_files.as_ref().map(|files| {
            let old = std::mem::replace(&mut updated.root_files, files.clone());
            (old, files.clone())
        }),
    };
    if updated == *config {
        ZoneSetDecision::AlreadySet(change)
    } else {
        ZoneSetDecision::Write { config: Box::new(updated), change }
    }
}
