//! folder_error_text: a folders refusal as one line of text, for a report that carries it inside a line of its own.

use folders::FolderError;

use super::folder_error_why;

/// folder_error_why's lines joined with "; ", or folders' Display where folder_error_why gives no line (Lock, Git,
/// Oplog and DiskProbe, which carry no next step of folders' own).
pub(crate) fn folder_error_text(error: &FolderError) -> String {
    let why = folder_error_why(error);
    if why.is_empty() {
        return error.to_string();
    }
    why.join("; ")
}
