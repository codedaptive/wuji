use std::path::PathBuf;

use super::{folder_positional, FolderCommand};
use crate::args::{check_partner_names, partner_names};
use wuji_types::landing_name;

pub(crate) fn parse_refresh_args(words: &[String]) -> Result<FolderCommand, String> {
    let (names, rest) = partner_names(words)?;
    if let Some((zone, request)) = names.iter().find_map(|name| Some((&name.zone, name.request.as_ref()?))) {
        let label = landing_name(zone, Some(request.as_str()));
        return Err(format!("--with {label}: folder refresh takes zones only"));
    }
    check_partner_names("", &names)?;
    let [path] = folder_positional("refresh", ["<path>"], &rest)?;
    let partners = names.into_iter().map(|name| name.zone).collect();
    Ok(FolderCommand::Refresh { path: PathBuf::from(path), partners })
}
