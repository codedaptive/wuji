//! split_lines: a version's bytes as its lines. Covered by line_diff_tests.

/// The lines of `bytes`, each ending at and keeping its `\n`; the last may lack one. Empty bytes have no lines.
pub(crate) fn split_lines(bytes: &[u8]) -> Vec<&[u8]> {
    bytes.split_inclusive(|&byte| byte == b'\n').collect()
}
