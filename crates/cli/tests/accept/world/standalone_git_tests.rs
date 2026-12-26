// codechi:test zut
use std::path::{Path, PathBuf};

use super::standalone_git::git_entry;

type Row = (&'static str, &'static [(&'static str, &'static str)], Option<&'static str>);

#[test]
fn git_entry_finds_the_first_folder_holding_git() {
    let rows: [Row; 3] = [
        ("git in second entry", &[("/m", "git")], Some("/m")),
        ("git in two entries", &[("/z", "git"), ("/m", "git")], Some("/z")),
        ("no git but mootx01", &[("/z", "mootx01")], None),
    ];
    let entries = ["/z", "/m", "/a"].map(PathBuf::from);
    for (row, held, expected) in rows {
        let executable = |folder: &Path, name: &str| held.iter().any(|(at, tool)| folder == Path::new(at) && name == *tool);
        assert_eq!(git_entry(&entries, executable).map(PathBuf::as_path), expected.map(Path::new), "row {row}");
    }
}
