// codechi:test rit
//! sweep_report with held folders: each gone, joined folder held is named on a `left gone folder` line after the
//! unreachable lines and in JSON held, never counted as swept; one held for snapshot work gets a drop command as next
//! (several joined by "; "), one held for an unreadable commit gets the why's suffix and no drop as
//! next, and an unreachable folder's next comes first. Each next is compared as a POSIX shell prints it
//! (fill_next_words with shell_word_for for POSIX): a path with a space is one quoted word there, raw on the lines.

use std::path::PathBuf;

use wuji_types::{HeldFolder, SetAsideSwept, SweptRefs, UnreachableFolder};

use super::sweep_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words, ExitCode, OutValue, Report};

const WORK: &str = "its last snapshot holds work its branch lacks";
const BAD: &str = "git cat-file failed: bad object abc";
const BAD_PRINTED: &str =
    "git cat-file failed: bad object abc; Wuji cannot read that commit, so the folder is kept as it is";
const UNREACHABLE_WHY: &str = "/v is on volume 9, the record names 7";
const NOT_SWEPT: &str = "build dirs not swept: no --idle-days";

fn swept(held: &[(&str, &str)], unreachable: &[&str]) -> SweptRefs {
    SweptRefs {
        deleted: Vec::new(),
        gone: Vec::new(),
        unreachable: unreachable
            .iter()
            .map(|path| UnreachableFolder { path: PathBuf::from(path), why: UNREACHABLE_WHY.to_string() })
            .collect(),
        held: held.iter().map(|(path, why)| HeldFolder { path: PathBuf::from(path), why: why.to_string() }).collect(),
    }
}

fn path_why(path: &str, why: &str) -> OutValue {
    OutValue::Object(vec![
        ("path".to_string(), OutValue::Text(path.to_string())),
        ("why".to_string(), OutValue::Text(why.to_string())),
    ])
}

/// The report expected with nothing swept: `unreachable` and `held` are (path, why) pairs as printed.
fn report(lines: &[&str], next: &str, unreachable: &[(&str, &str)], held: &[(&str, &str)]) -> Report {
    Report {
        verb: "sweep".to_string(),
        exit: ExitCode::Done,
        outcome: "nothing-to-sweep".to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: None,
        next: next.to_string(),
        fields: vec![
            ("deleted".to_string(), OutValue::Texts(vec![])),
            ("gone".to_string(), OutValue::Texts(vec![])),
            ("unreachable".to_string(), OutValue::List(unreachable.iter().map(|(p, w)| path_why(p, w)).collect())),
            ("held".to_string(), OutValue::List(held.iter().map(|(p, w)| path_why(p, w)).collect())),
            ("removed".to_string(), OutValue::Texts(vec![])),
            ("freed_bytes".to_string(), OutValue::Null),
            ("set_aside".to_string(), OutValue::Texts(vec![])),
            ("set_aside_left".to_string(), OutValue::List(vec![])),
        ],
    }
}

#[test]
fn sweep_report_held_cases() {
    let rows: Vec<(&str, SweptRefs, Report)> = vec![
        (
            "one folder held for snapshot work is nothing to sweep, with the drop as next",
            swept(&[("/w/held", WORK)], &[]),
            report(
                &[
                    "left gone folder /w/held: its last snapshot holds work its branch lacks",
                    "nothing to sweep",
                    NOT_SWEPT,
                ],
                "ccwuji folder remove /w/held --drop --actor <name>",
                &[],
                &[("/w/held", WORK)],
            ),
        ),
        (
            "two folders held for snapshot work each get a drop, joined",
            swept(&[("/w/a", WORK), ("/w/b", WORK)], &[]),
            report(
                &[
                    "left gone folder /w/a: its last snapshot holds work its branch lacks",
                    "left gone folder /w/b: its last snapshot holds work its branch lacks",
                    "nothing to sweep",
                    NOT_SWEPT,
                ],
                "ccwuji folder remove /w/a --drop --actor <name>; ccwuji folder remove /w/b --drop --actor <name>",
                &[],
                &[("/w/a", WORK), ("/w/b", WORK)],
            ),
        ),
        (
            "a held path with a space is one quoted word in the drop, raw on its line",
            swept(&[("/w/a b", WORK)], &[]),
            report(
                &[
                    "left gone folder /w/a b: its last snapshot holds work its branch lacks",
                    "nothing to sweep",
                    NOT_SWEPT,
                ],
                "ccwuji folder remove '/w/a b' --drop --actor <name>",
                &[],
                &[("/w/a b", WORK)],
            ),
        ),
        (
            "a folder held for an unreadable commit says Wuji cannot read it and gets no next",
            swept(&[("/w/bad", BAD)], &[]),
            report(
                &[
                    "left gone folder /w/bad: git cat-file failed: bad object abc; Wuji cannot read that commit, so \
                     the folder is kept as it is",
                    "nothing to sweep",
                    NOT_SWEPT,
                ],
                "nothing to do",
                &[],
                &[("/w/bad", BAD_PRINTED)],
            ),
        ),
        (
            "a held folder beside an unreachable one: the held line follows, next is to reach the volume",
            swept(&[("/w/held", WORK)], &["/v/fix"]),
            report(
                &[
                    "left unreachable folder /v/fix: /v is on volume 9, the record names 7",
                    "left gone folder /w/held: its last snapshot holds work its branch lacks",
                    "nothing to sweep",
                    NOT_SWEPT,
                ],
                "reach the volume each was on, then sweep again",
                &[("/v/fix", UNREACHABLE_WHY)],
                &[("/w/held", WORK)],
            ),
        ),
    ];
    for (case, swept, expected) in rows {
        let mut got = sweep_report(&swept, None, &SetAsideSwept::default());
        got.next = fill_next_words(&got.next, |word| shell_word_for(word, false));
        assert_eq!(got, expected, "{case}");
    }
}
