//! step_why: the OplogError a refused folders step gives the op log, whose Display is the step-refused record's why.

use wuji_types::OplogError;

use crate::make::FolderError;

/// The OplogError for a step's refusal `e`: git's error and a file error as they are (a file error keeps its path,
/// kind and text, since io::Error is not Clone), anything else (MoveRefused among them) as StepRefused with the
/// error's own text, so the failed record's why is the refusal itself.
pub(crate) fn step_why(e: &FolderError) -> OplogError {
    match e {
        FolderError::Git(e) => OplogError::Git(e.clone()),
        FolderError::Io { path, source } => OplogError::Io {
            path: path.clone(),
            source: std::io::Error::new(source.kind(), source.to_string()),
        },
        other => OplogError::StepRefused { why: other.to_string() },
    }
}
