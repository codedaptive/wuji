// codechi:test zut
use std::path::Path;

use super::standalone_lacks::lacks_beside;

type Row = (&'static str, &'static [(&'static str, &'static str)], &'static str, Option<bool>);

#[test]
fn lacks_beside_reports_a_restricted_tool_in_gits_folder() {
    let rows: [Row; 4] = [
        ("mootx01 beside git", &[("/m", "git"), ("/m", "mootx01")], " holds mootx01,", Some(true)),
        ("git alone", &[("/m", "git")], " holds mootx01,", None),
        ("mootx01 elsewhere", &[("/m", "git"), ("/z", "mootx01")], " holds mootx01,", None),
        ("dan beside git", &[("/m", "git"), ("/m", "dan")], " holds dan,", Some(true)),
    ];
    for (row, held, token, expected) in rows {
        let executable = |folder: &Path, name: &str| held.iter().any(|(at, tool)| folder == Path::new(at) && name == *tool);
        assert_eq!(lacks_beside(Path::new("/m/git"), executable).map(|message| message.contains(token)), expected, "row {row}");
    }
}
