//! Reads `<common>/wuji/oplog.jsonl` from its end and gives one op's moves while its intent is open, for the
//! guard hook. open_intent_in_lines_tests covers the decision over lines in memory. The file reading is covered
//! by the crate's integration tests: tests/oplog/attribution.rs (an open intent's moves come back; after its
//! Done or Failed record, None; a missing log gives None; a directory at the log path is an Io error naming
//! the path; a torn last line is skipped) and tests/oplog/open_intent_tail.rs (on a log of thousands of
//! records, the same answer as a whole-log read; an early malformed line past the answer is never decoded).

use std::fs::File;
use std::io::{self, ErrorKind};
use std::path::Path;

use super::open_intent_in_lines;
use crate::store::{lines_from_end, oplog_path, OplogError, RefMove};

/// Bytes per backward read: a few hundred typical records, so the usual lookup (an intent near the end)
/// takes one read while memory stays small.
const CHUNK: usize = 64 * 1024;

/// `op_id`'s planned moves when its newest record in the log at `common` is its Intent, else None. Reads
/// backwards and stops at that record; a torn line is skipped, any other bad line before it is Malformed. A
/// missing log is None; any other failure to open or read it, or a log path that is not a regular file, is
/// Io naming the log's path.
pub fn open_intent(common: &Path, op_id: &str) -> Result<Option<Vec<RefMove>>, OplogError> {
    let path = oplog_path(common);
    let io_error = |source| OplogError::Io {
        path: path.clone(),
        source,
    };
    let file = match File::open(&path) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(io_error(e)),
    };
    // On macOS a directory opens as a file, and its seek length says nothing about its content.
    if !file.metadata().map_err(io_error)?.is_file() {
        return Err(io_error(io::Error::new(
            ErrorKind::InvalidInput,
            "the op log is not a regular file",
        )));
    }
    let lines = lines_from_end(file, CHUNK).map(|line| line.map_err(io_error));
    open_intent_in_lines(lines, op_id)
}
