use crate::landing::{decode_landing_state, landing_state_path, LandingState};
use std::io;
use std::path::Path;
use wuji_api::FileSystem;
use wuji_types::LandingStateError;

pub(crate) fn read_landing_state(
    fs: &dyn FileSystem,
    common: &Path,
) -> Result<Option<LandingState>, LandingStateError> {
    let path = landing_state_path(common);
    let bytes = match fs.read(&path) {
        Ok(Some(bytes)) => bytes,
        Ok(None) => return Ok(None),
        Err(source) => return Err(LandingStateError::Read { path, source }),
    };
    let text = match String::from_utf8(bytes) {
        Ok(text) => text,
        Err(_) => {
            let source = io::Error::new(io::ErrorKind::InvalidData, "stream did not contain valid UTF-8");
            return Err(LandingStateError::Read { path, source });
        }
    };
    decode_landing_state(&text).map(Some).map_err(|reason| LandingStateError::Corrupt { path, reason })
}
