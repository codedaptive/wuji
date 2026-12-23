use crate::optional::optional;
use std::ffi::OsString;
use std::io;
use std::path::Path;

pub(crate) fn list(dir: &Path) -> io::Result<Option<Vec<OsString>>> {
    let Some(entries) = optional(std::fs::read_dir(dir))? else {
        return Ok(None);
    };
    let mut names = entries.map(|e| e.map(|e| e.file_name())).collect::<io::Result<Vec<_>>>()?;
    names.sort_unstable();
    Ok(Some(names))
}
