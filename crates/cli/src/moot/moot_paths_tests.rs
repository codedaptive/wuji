// codechi:test zit
//! moot_paths: noted paths first, else a join's or resolve's files; at most 50 kept, the rest counted.

use super::moot_paths;
use crate::report::{ExitCode, OutValue, Report};

fn report(verb: &str, files: &[String]) -> Report {
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Conflict,
        outcome: "conflicted".to_string(),
        lines: Vec::new(),
        owner: None,
        next: "ccwuji resolve".to_string(),
        fields: vec![("files".to_string(), OutValue::Texts(files.to_vec()))],
    }
}

fn paths(count: usize) -> Vec<String> {
    (1..=count).map(|n| format!("p{n}")).collect()
}

#[test]
fn paths_capped_at_fifty() {
    let rows: Vec<(&str, Report, Vec<String>, usize, u64)> = vec![
        ("no files", report("join", &[]), vec![], 0, 0),
        ("50 files", report("join", &paths(50)), vec![], 50, 0),
        ("51 files", report("resolve", &paths(51)), vec![], 50, 1),
        ("120 files", report("join", &paths(120)), vec![], 50, 70),
        ("files of another verb", report("land", &paths(3)), vec![], 0, 0),
        ("noted wins", report("join", &paths(3)), vec!["n1".to_string(), "n2".to_string()], 2, 0),
        ("noted overlap paths", report("overlap", &[]), paths(51), 50, 1),
    ];
    for (name, answer, noted, kept, more) in rows {
        let (got, got_more) = moot_paths(&answer, &noted);
        let source = if noted.is_empty() { paths(120) } else { noted.clone() };
        assert_eq!(got, source[..kept].to_vec(), "{name}");
        assert_eq!(got_more, more, "{name}");
    }
}
