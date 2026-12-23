use std::path::Path;

use super::{ancestor_link_why, BuildDirClone};

pub fn ancestor_refusal(
    dir: &str,
    parent_link: Option<&Path>,
    folder_link: Option<&Path>,
) -> Option<BuildDirClone> {
    let (side, link) = parent_link
        .map(|link| ("parent's", link))
        .or(folder_link.map(|link| ("folder's", link)))?;
    Some(BuildDirClone::Refused { dir: dir.to_string(), why: ancestor_link_why(dir, side, link) })
}
