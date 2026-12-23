use std::collections::BTreeMap;

use super::ZoneSetArgs;
use crate::args::zone_sub_verb;
use crate::init::{init_flag_value, parse_zone_flag};

pub fn parse_zone_set_args(rest: &[String]) -> Result<ZoneSetArgs, String> {
    zone_sub_verb(rest)?;
    let mut words = rest.iter().skip(1);
    let mut zones = BTreeMap::new();
    let mut files = Vec::new();
    let mut none = false;
    let mut add = false;
    while let Some(word) = words.next() {
        match word.as_str() {
            "--root-file" => files.push(init_flag_value(word, words.next())?),
            "--root-files-none" => set_once(&mut none, word)?,
            "--add" => set_once(&mut add, word)?,
            _ if word.starts_with("--") => return Err(format!("unknown zone set argument {word:?}")),
            _ if !zones.is_empty() => return Err(format!("unexpected argument {word:?}")),
            _ => parse_zone_flag(&mut zones, word, "zone set")?,
        }
    }
    let root_files = match (none, files.is_empty()) {
        (true, false) => return Err("--root-files-none is refused with --root-file".to_string()),
        (false, true) => None,
        _ => Some(files),
    };
    let Some((zone, entry)) = zones.pop_first() else {
        return Err("zone set needs <zone>=[<path>[,<path>...]]".to_string());
    };
    Ok(ZoneSetArgs { zone, paths: entry.paths, root_files, add })
}

fn set_once(seen: &mut bool, flag: &str) -> Result<(), String> {
    if *seen {
        return Err(format!("{flag} is given twice"));
    }
    *seen = true;
    Ok(())
}
