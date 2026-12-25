use super::line_versions;
use crate::release::policy::{LineBranch, LineVersion};

#[test]
fn line_versions_lists_each_version_a_name_gives_newest_first() {
    let branches = [
        LineBranch { role: "develop".to_string(), name: "develop-{major}.{minor}.x".to_string() },
        LineBranch { role: "candidate".to_string(), name: "candidate-{major}.{minor}.x".to_string() },
    ];
    let version = |major, minor| LineVersion { major, minor };
    let rows: [(&str, &[&str], Vec<LineVersion>); 3] = [
        ("no line branch", &["main", "develop", "integration"], vec![]),
        (
            "versions by number, once each",
            &["develop-3.3.x", "candidate-3.3.x", "develop-4.0.x", "develop-3.10.x", "main"],
            vec![version(4, 0), version(3, 10), version(3, 3)],
        ),
        ("a name with a leading zero gives none", &["candidate-03.3.x", "develop-2.1.x"], vec![version(2, 1)]),
    ];
    for (name, names, want) in rows {
        assert_eq!(line_versions(&branches, names), want, "{name}");
    }
}
