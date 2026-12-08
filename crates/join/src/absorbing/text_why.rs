//! text_why: why a path is left whole for its two versions' bytes. text_why_tests covers plain text, T's side with
//! a NUL at bytes 0 and 7999 and only at 8000, and the folder's side with a NUL at byte 3.

/// `not a text file` when either version holds a NUL byte in its first 8000 bytes, the test git uses to tell a
/// binary file; None otherwise.
pub(crate) fn text_why(t: &[u8], folder: &[u8]) -> Option<&'static str> {
    [t, folder].iter().any(|bytes| bytes.iter().take(8000).any(|&b| b == 0)).then_some("not a text file")
}
