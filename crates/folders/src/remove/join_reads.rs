use std::path::Path;

use super::ContentOn;
use crate::make::FolderError;

pub(crate) struct JoinReads<'a> {
    pub(crate) origin: Option<&'a str>,
    pub(crate) recorded: &'a dyn Fn() -> Result<Option<Option<ContentOn>>, FolderError>,
    pub(crate) receipts: &'a dyn Fn(&Path) -> bool,
}
