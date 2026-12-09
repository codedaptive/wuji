//! read_set_aside_record: reads one set-aside file (SPEC-folders WO-folders-8 "Set aside").
//! No unit test: it reads a file. decode_set_aside_record_tests covers the text; the sweep_set_aside ZITs in
//! tests/folders/ cover the file read.

use std::path::Path;

use super::{decode_set_aside_record, SetAsideRecord};

/// The record in the file at `path`, or why not: the read error's text, or decode_set_aside_record's refusal.
pub(crate) fn read_set_aside_record(path: &Path) -> Result<SetAsideRecord, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    decode_set_aside_record(&text)
}
