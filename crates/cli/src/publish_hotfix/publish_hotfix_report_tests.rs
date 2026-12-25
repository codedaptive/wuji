// codechi:test rit
//! publish_hotfix_report: each HotfixOutcome's exit, outcome, lines, owner, next and fields, as SPEC-cli 06's
//! publish-hotfix row gives them (the landing-in-flight line and the after-publish --move next word for word).

use std::path::Path;

use wuji_types::{HotfixOutcome, LandRefs, Oid};

use super::publish_hotfix_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words,ExitCode, OutValue, Report};

const HOTFIX: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
const FOUND: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
const PARENT: &str = "9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e";
const OTHER: &str = "3a7d1c9e5b2f8a4d6c0e9b1f7a3d5c8e2b4f6a90";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

fn report(exit: ExitCode, outcome: &str, lines: &[&str], owner: Option<&str>, next: &str) -> Report {
    Report {
        verb: "publish-hotfix".to_string(),
        exit,
        outcome: outcome.to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: owner.map(ToString::to_string),
        next: next.to_string(),
        fields: Vec::new(),
    }
}

fn text(name: &str, value: &str) -> (String, OutValue) {
    (name.to_string(), OutValue::Text(value.to_string()))
}

fn flag(name: &str, value: bool) -> (String, OutValue) {
    (name.to_string(), OutValue::Bool(value))
}

/// One row: its name, the outcome, push, in_flight, zones, folder, and the report expected.
type Row<'a> = (&'a str, HotfixOutcome, bool, bool, &'a [String], Option<&'a Path>, Report);

#[test]
fn publish_hotfix_report_cases() {
    let published = |integration_followed, pushed| HotfixOutcome::Published { origin: oid(HOTFIX), integration_followed, pushed };
    let zones = ["cli".to_string(), "land".to_string()];
    let spaced = ["my zone".to_string()];
    let folder = Path::new("/work/integration");
    let published_fields = |pushed, followed| vec![text("origin", HOTFIX), flag("pushed", pushed), flag("integration_followed", followed)];
    let rows: Vec<Row> = vec![
        (
            "pushed, integration followed with its folder",
            published(true, true),
            true,
            false,
            &zones,
            Some(folder),
            Report {
                fields: published_fields(true, true),
                ..report(
                    ExitCode::Done,
                    "published",
                    &[
                        &format!("published the hotfix {HOTFIX}: origin's main and the local main are at it"),
                        &format!("integration followed it to {HOTFIX}"),
                        &format!("moved the integration folder /work/integration to {HOTFIX}"),
                    ],
                    None,
                    "ccwuji after-publish --move cli --move land --actor <name>",
                )
            },
        ),
        (
            "not pushed, a landing in flight stays",
            published(false, false),
            false,
            true,
            &zones[..1],
            None,
            Report {
                fields: published_fields(false, false),
                ..report(
                    ExitCode::Done,
                    "published",
                    &[
                        &format!("published the hotfix {HOTFIX}: the local main is at it; nothing was pushed to origin"),
                        "the landing in flight stays; its publish will land it again on the new origin",
                    ],
                    None,
                    "ccwuji after-publish --move cli --actor <name>",
                )
            },
        ),
        (
            "integration off the old origin with no landing, no zones",
            published(false, true),
            true,
            false,
            &[],
            None,
            Report {
                fields: published_fields(true, false),
                ..report(
                    ExitCode::Done,
                    "published",
                    &[
                        &format!("published the hotfix {HOTFIX}: origin's main and the local main are at it"),
                        "integration was not at the old main, so it stays where it is",
                    ],
                    None,
                    "nothing to do",
                )
            },
        ),
        (
            "origin moved, the integration folder with it",
            HotfixOutcome::OriginMoved { found: oid(FOUND) },
            true,
            false,
            &zones,
            Some(folder),
            Report {
                fields: vec![text("found", FOUND), text("folder", "/work/integration"), flag("pushed", false)],
                ..report(
                    ExitCode::Refused,
                    "origin-moved",
                    &[
                        &format!("someone else moved origin's main to {FOUND}; the hotfix was not published"),
                        &format!("the local main caught up to {FOUND} and nothing was backed out"),
                        &format!("moved the integration folder /work/integration to {FOUND}"),
                    ],
                    Some(&format!("whoever pushed {FOUND} to origin")),
                    &format!("put the fix on {FOUND}, then ccwuji publish-hotfix <commit> --actor <name>"),
                )
            },
        ),
        (
            "origin moved, no folder",
            HotfixOutcome::OriginMoved { found: oid(FOUND) },
            true,
            true,
            &zones,
            None,
            Report {
                fields: vec![text("found", FOUND), ("folder".to_string(), OutValue::Null), flag("pushed", false)],
                ..report(
                    ExitCode::Refused,
                    "origin-moved",
                    &[
                        &format!("someone else moved origin's main to {FOUND}; the hotfix was not published"),
                        &format!("the local main caught up to {FOUND} and nothing was backed out"),
                    ],
                    Some(&format!("whoever pushed {FOUND} to origin")),
                    &format!("put the fix on {FOUND}, then ccwuji publish-hotfix <commit> --actor <name>"),
                )
            },
        ),
        (
            "not on origin, push off",
            HotfixOutcome::NotOnOrigin { parents: vec![oid(PARENT), oid(OTHER)], origin: oid(FOUND) },
            false,
            false,
            &zones,
            None,
            Report {
                fields: vec![
                    ("parents".to_string(), OutValue::Texts(vec![PARENT.to_string(), OTHER.to_string()])),
                    text("origin", FOUND),
                    flag("pushed", false),
                ],
                ..report(
                    ExitCode::Refused,
                    "not-on-origin",
                    &[
                        &format!("the hotfix's parents are {PARENT}, {OTHER}, not the local main's tip {FOUND} alone"),
                        "nothing was moved",
                    ],
                    Some("whoever made the hotfix"),
                    &format!(
                        "put the fix on {FOUND}, one commit whose only parent is {FOUND}, then ccwuji publish-hotfix \
                         <commit> --no-push --actor <name>"
                    ),
                )
            },
        ),
        (
            "a zone with a space",
            published(false, false),
            false,
            true,
            &spaced,
            None,
            Report {
                fields: published_fields(false, false),
                ..report(
                    ExitCode::Done,
                    "published",
                    &[
                        &format!("published the hotfix {HOTFIX}: the local main is at it; nothing was pushed to origin"),
                        "the landing in flight stays; its publish will land it again on the new origin",
                    ],
                    None,
                    "ccwuji after-publish --move 'my zone' --actor <name>",
                )
            },
        ),
    ];
    for (name, outcome, push, in_flight, zones, folder, expected) in rows {
        let mut got = publish_hotfix_report(&outcome, push, &refs(), in_flight, zones, folder);
        got.next = fill_next_words(&got.next, |word| shell_word_for(word, false));
        assert_eq!(got, expected, "{name}");
    }
}
