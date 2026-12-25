// codechi:test zut
use std::path::{Path, PathBuf};

use super::standalone_path::standalone_path;

type Row = (&'static str, &'static [(&'static str, &'static str)], &'static [&'static str]);

#[test]
fn a_folder_holding_one_of_the_four_tools_is_dropped() {
    let rows: [Row; 6] = [
        ("only git", &[("/z", "git"), ("/m", "git")], &["/z", "/m", "/a"]),
        ("dan", &[("/m", "dan")], &["/z", "/a"]),
        ("ccting", &[("/z", "ccting")], &["/m", "/a"]),
        ("ccjin", &[("/a", "ccjin")], &["/z", "/m"]),
        ("mootx01 beside git", &[("/m", "git"), ("/m", "mootx01")], &["/z", "/a"]),
        ("tools in two folders", &[("/z", "dan"), ("/a", "ccjin")], &["/m"]),
    ];
    let entries = ["/z", "/m", "/a"].map(PathBuf::from);
    for (row, held, kept) in rows {
        let executable = |folder: &Path, name: &str| held.iter().any(|(at, tool)| folder == Path::new(at) && name == *tool);
        let kept: Vec<PathBuf> = kept.iter().map(PathBuf::from).collect();
        assert_eq!(standalone_path(&entries, executable), kept, "row {row}");
    }
}
