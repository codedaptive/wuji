// codechi:test zut
use std::path::{Path, PathBuf};

use super::without_verbatim::without_verbatim;

#[test]
fn without_verbatim_normalizes_windows_prefixes() {
    let rows = [
        ("verbatim drive", r"\\?\C:\Program Files\Git\cmd", r"C:\Program Files\Git\cmd"),
        ("verbatim unc", r"\\?\UNC\server\share\git", r"\\server\share\git"),
        ("unix path", "/opt/homebrew/bin", "/opt/homebrew/bin"),
        ("ordinary drive", r"C:\x", r"C:\x"),
    ];
    for (row, input, expected) in rows {
        assert_eq!(without_verbatim(Path::new(input)), PathBuf::from(expected), "row {row}");
    }
}
