use std::io;
use std::path::Path;

use wuji_api::FileSystem;

use super::{decode_set_aside_record, SetAsideRecord};
use crate::record::utf8_text;

pub(crate) fn read_set_aside_record(fs: &dyn FileSystem, path: &Path) -> Result<SetAsideRecord, String> {
    let bytes = fs.read(path).map_err(|e| e.to_string())?
        .ok_or_else(|| io::Error::from(io::ErrorKind::NotFound).to_string())?;
    let text = utf8_text(bytes).map_err(|e| e.to_string())?;
    decode_set_aside_record(&text)
}
