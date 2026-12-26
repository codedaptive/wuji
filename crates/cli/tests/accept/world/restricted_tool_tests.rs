// codechi:test zut
use std::path::Path;

use super::restricted_tool::restricted_tool;

type Row = (&'static str, &'static [(&'static str, &'static str)], Option<&'static str>);

#[test]
fn restricted_tool_finds_the_first_tool_in_the_folder() {
    let rows: [Row; 5] = [
        ("only git", &[("/git", "git")], None),
        ("mootx01 beside git", &[("/git", "git"), ("/git", "mootx01")], Some("mootx01")),
        ("dan", &[("/git", "dan")], Some("dan")),
        ("list order", &[("/git", "ccjin"), ("/git", "ccting")], Some("ccting")),
        ("another folder", &[("/other", "dan")], None),
    ];
    for (row, held, expected) in rows {
        let executable = |folder: &Path, name: &str| held.iter().any(|(at, tool)| folder == Path::new(at) && name == *tool);
        assert_eq!(restricted_tool(Path::new("/git"), executable), expected, "row {row}");
    }
}
