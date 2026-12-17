// codechi:test zit
//! presence_decision: each root answer, walk answer and record volume, and the presence it decides
//! (SPEC-folders WO-folders-8 "Three answers"). A why is checked only for the paths and volumes it must name.

use std::path::{Path, PathBuf};

use super::{presence_decision, GoneEvidence, Presence, RootAnswer, WalkAnswer};

enum Expect {
    Present,
    Gone(GoneEvidence),
    Unreachable(&'static [&'static str]),
}

#[test]
fn presence_decision_answers_each_case() {
    let not_found = |walk| RootAnswer::NotFound(walk);
    let ancestor = |volume| WalkAnswer::Ancestor { path: PathBuf::from("/vol/zones"), volume };
    let rows: Vec<(&str, RootAnswer, Option<u64>, Expect)> = vec![
        ("folder", RootAnswer::Folder, Some(7), Expect::Present),
        ("not a folder", RootAnswer::NotFolder, Some(7), Expect::Unreachable(&["/vol/zones/f1"])),
        (
            "lstat failed",
            RootAnswer::Failed("permission denied".to_string()),
            Some(7),
            Expect::Unreachable(&["/vol/zones/f1", "permission denied"]),
        ),
        (
            "walk failed",
            not_found(WalkAnswer::Failed { path: PathBuf::from("/vol/locked"), why: "i/o error".to_string() }),
            Some(7),
            Expect::Unreachable(&["/vol/locked", "i/o error"]),
        ),
        ("no ancestor", not_found(WalkAnswer::NoAncestor), Some(7), Expect::Unreachable(&["/vol/zones/f1"])),
        ("record without volume", not_found(ancestor(7)), None, Expect::Unreachable(&["/vol/zones/f1"])),
        (
            "same volume",
            not_found(ancestor(7)),
            Some(7),
            Expect::Gone(GoneEvidence {
                record_volume: 7,
                ancestor: PathBuf::from("/vol/zones"),
                ancestor_volume: 7,
            }),
        ),
        ("other volume", not_found(ancestor(9)), Some(7), Expect::Unreachable(&["/vol/zones", "7", "9"])),
    ];
    let mut failures = Vec::new();
    for (name, answer, record_volume, expect) in rows {
        let actual = presence_decision(Path::new("/vol/zones/f1"), &answer, record_volume);
        let ok = match (&expect, &actual) {
            (Expect::Present, Presence::Present) => true,
            (Expect::Gone(evidence), Presence::Gone { evidence: got }) => evidence == got,
            (Expect::Unreachable(tokens), Presence::Unreachable { why }) => tokens.iter().all(|t| why.contains(t)),
            _ => false,
        };
        if !ok {
            failures.push(format!("{name}: got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
