use std::io;
use std::path::Path;

use wuji_api::FileSystem;

use super::{decode_set_aside_record, SetAsideRecord};

pub(crate) fn read_set_aside_record(fs: &dyn FileSystem, path: &Path) -> Result<SetAsideRecord, String> {
    let bytes = fs.read(path).map_err(|e| e.to_string())?
        .ok_or_else(|| io::Error::from_raw_os_error(2).to_string())?;
    let text = String::from_utf8(bytes).map_err(|_| {
        io::Error::new(io::ErrorKind::InvalidData, "stream did not contain valid UTF-8").to_string()
    })?;
    decode_set_aside_record(&text)
}
