//! The words of `ccwuji folder refresh`, read into a FolderCommand::Refresh.

use std::path::PathBuf;

use super::{folder_positional, FolderCommand};
use crate::args::{check_partner_names, partner_names};

/// `folder refresh <path> [--with <zone>]...`: the --with partners (partner_names, in order, anywhere among the
/// words) and exactly one positional path (folder_positional). Refresh takes zones only, so a `<zone>/<request>`
/// partner is refused naming it; a zone given twice is refused as check_partner_names refuses it. Whether a partner
/// is the folder's own zone is known only once its record is read, so the runner checks that.
pub(crate) fn parse_refresh_args(words: &[String]) -> Result<FolderCommand, String> {
    let (names, rest) = partner_names(words)?;
    if let Some((zone, request)) = names.iter().find_map(|name| Some((&name.zone, name.request.as_ref()?))) {
        return Err(format!("--with {zone}/{request}: folder refresh takes zones only"));
    }
    // No zone is named "", so this checks only that no zone is given twice.
    check_partner_names("", &names)?;
    let [path] = folder_positional("refresh", ["<path>"], &rest)?;
    let partners = names.into_iter().map(|name| name.zone).collect();
    Ok(FolderCommand::Refresh { path: PathBuf::from(path), partners })
}
