//! folder_error_text: a folders refusal as one line of text, for a report that carries it inside a line of its own.

use folders::FolderError;

use super::folder_error_why_for;

/// folder_error_why_for's lines for `own_folder` (as folder_error_why_for takes it) joined with "; ", or folders'
/// Display where it gives no line (Lock, Git, Oplog and DiskProbe, which carry no next step of folders' own).
pub(crate) fn folder_error_text(error: &FolderError, own_folder: bool) -> String {
    let why = folder_error_why_for(error, own_folder);
    if why.is_empty() {
        return error.to_string();
    }
    why.join("; ")
}
