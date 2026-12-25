// codechi:test zut

use super::{zone_set_report, ZoneSetChange};
use verbs::report::{ExitCode, OutValue};

struct Case {
    name: &'static str,
    written: bool,
    zone: &'static str,
    added: bool,
    old: Option<&'static [&'static str]>,
    new: &'static [&'static str],
    roots: Option<(&'static [&'static str], &'static [&'static str])>,
    outcome: &'static str,
    lines: &'static [&'static str],
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_string()).collect()
}

fn change(case: &Case) -> ZoneSetChange {
    ZoneSetChange {
        zone: case.zone.into(),
        added: case.added,
        old_paths: case.old.map(strings),
        new_paths: strings(case.new),
        root_files: case.roots.map(|(before, after)| (strings(before), strings(after))),
    }
}

fn texts(items: &[&str]) -> OutValue {
    OutValue::Texts(strings(items))
}

#[test]
fn zone_set_report_cases() {
    let rows = [
        Case {
            name: "set",
            written: true,
            zone: "core",
            added: false,
            old: Some(&["src", "sub"]),
            new: &["lib", "tools"],
            roots: None,
            outcome: "set",
            lines: &["zone core paths: src, sub -> lib, tools", "a folder made from now on takes these; one already made keeps its paths until it is refreshed"],
        },
        Case {
            name: "already set",
            written: false,
            zone: "core",
            added: false,
            old: Some(&["src", "sub"]),
            new: &["src", "sub"],
            roots: None,
            outcome: "already-set",
            lines: &["zone core paths: src, sub -> src, sub", "a folder made from now on takes these; one already made keeps its paths until it is refreshed"],
        },
        Case {
            name: "empty paths",
            written: true,
            zone: "core",
            added: false,
            old: Some(&["src"]),
            new: &[],
            roots: None,
            outcome: "set",
            lines: &["zone core paths: src -> (none)", "a folder made from now on takes these; one already made keeps its paths until it is refreshed"],
        },
        Case {
            name: "added zone",
            written: true,
            zone: "new",
            added: true,
            old: None,
            new: &["lib"],
            roots: None,
            outcome: "set",
            lines: &["zone new paths: (not listed) -> lib", "a folder made from now on takes these; one already made keeps its paths until it is refreshed"],
        },
        Case {
            name: "root files",
            written: true,
            zone: "core",
            added: false,
            old: Some(&["src"]),
            new: &["lib"],
            roots: Some((&["root.txt"], &["one", "two"])),
            outcome: "set",
            lines: &["zone core paths: src -> lib", "root files: root.txt -> one, two", "a folder made from now on takes these; one already made keeps its paths until it is refreshed"],
        },
        Case {
            name: "root files none",
            written: false,
            zone: "core",
            added: false,
            old: Some(&["src"]),
            new: &["src"],
            roots: Some((&["root.txt"], &[])),
            outcome: "already-set",
            lines: &["zone core paths: src -> src", "root files: root.txt -> (none)", "a folder made from now on takes these; one already made keeps its paths until it is refreshed"],
        },
    ];
    for case in rows {
        let report = zone_set_report(&change(&case), case.written);
        assert_eq!(report.exit, ExitCode::Done, "{}", case.name);
        assert_eq!(report.outcome, case.outcome, "{}", case.name);
        assert_eq!(report.lines, case.lines.iter().map(|line| (*line).to_string()).collect::<Vec<_>>(), "{}", case.name);
        assert_eq!(report.next, "ccwuji folder refresh <zone folder path> --actor <name>", "{}", case.name);
        let paths = OutValue::Object(vec![
            ("old".into(), case.old.map_or(OutValue::Null, texts)),
            ("new".into(), texts(case.new)),
        ]);
        let root_files = case.roots.map_or(OutValue::Null, |(before, after)| OutValue::Object(vec![
            ("old".into(), texts(before)),
            ("new".into(), texts(after)),
        ]));
        assert_eq!(report.fields, vec![
            ("zone".into(), OutValue::Text(case.zone.into())),
            ("added".into(), OutValue::Bool(case.added)),
            ("paths".into(), paths),
            ("root_files".into(), root_files),
        ], "{}", case.name);
    }
}
