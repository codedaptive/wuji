// codechi:test zut
use wuji_types::Oid;

use super::squash_published_report;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words,ExitCode, OutValue::{List, Object, Text}, Report};

#[test]
fn reports_published_squashes_in_order() {
    let first = "9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e";
    let second = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
    let core = ("core".to_string(), Oid::parse(first).unwrap());
    let line = format!("zone core's squash {first} is on origin: --move replays only after a hotfix");
    let entry = Object(vec![("zone".into(), Text("core".into())), ("commit".into(), Text(first.into()))]);
    for (published, lines, entries, next) in [
        (vec![core.clone()], vec![line.clone()], vec![entry.clone()], "ccwuji after-publish core"),
        (
            vec![core, ("b".into(), Oid::parse(second).unwrap())],
            vec![line, format!("zone b's squash {second} is on origin: --move replays only after a hotfix")],
            vec![entry, Object(vec![("zone".into(), Text("b".into())), ("commit".into(), Text(second.into()))])],
            "ccwuji after-publish core, then ccwuji after-publish b",
        ),
        (
            vec![("a b".into(), Oid::parse(first).unwrap())],
            vec![format!("zone a b's squash {first} is on origin: --move replays only after a hotfix")],
            vec![Object(vec![("zone".into(), Text("a b".into())), ("commit".into(), Text(first.into()))])],
            "ccwuji after-publish 'a b'",
        ),
    ] {
        let mut actual = squash_published_report(&published);
        actual.next = fill_next_words(&actual.next, |word| shell_word_for(word, false));
        assert_eq!(actual, Report {
            verb: "after-publish".into(),
            exit: ExitCode::Refused,
            outcome: "refused".into(),
            lines,
            owner: Some("the caller".into()),
            next: next.into(),
            fields: vec![("squash_published".into(), List(entries))],
        }, "{published:?}");
    }
}
