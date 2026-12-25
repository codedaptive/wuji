//! cap_refused_line: save's line for a new file the size cap left unsaved, shared by save_report, status_lines and
//! absorb's runner. cap_refused_line_tests covers it.

use wuji_types::RefusedFile;

/// `not saved: <path> is <size> bytes, over the size cap of <cap> bytes`.
pub fn cap_refused_line(file: &RefusedFile) -> String {
    format!("not saved: {} is {} bytes, over the size cap of {} bytes", file.path.display(), file.size, file.cap)
}
