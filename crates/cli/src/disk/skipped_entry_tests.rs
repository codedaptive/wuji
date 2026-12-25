// codechi:test zut
use wuji_types::{FolderKind, ListedRecord, SkipKind};

use super::disk_report_tests::gone;
use super::skipped_entry;

#[test]
fn each_skip_names_its_reason_and_own_next_step() {
    for (path, kind, skip, line, json) in [
        (
            "/w/gone", FolderKind::Request, gone().kind,
            "/w/gone was not measured: its folder is gone; next: ccwuji folder remove /w/gone --actor <name>",
            r#"{"path":"/w/gone","presence":"gone","why":null,"next":"ccwuji folder remove /w/gone --actor <name>"}"#,
        ),
        (
            "/w/core", FolderKind::Zone, gone().kind,
            "/w/core was not measured: its folder is gone; next: ccwuji folder remove /w/core --force --actor <name>",
            r#"{"path":"/w/core","presence":"gone","why":null,"next":"ccwuji folder remove /w/core --force --actor <name>"}"#,
        ),
        (
            "/w/try", FolderKind::Attempt(2), gone().kind,
            "/w/try was not measured: its folder is gone; next: ccwuji folder remove /w/try --force --actor <name>",
            r#"{"path":"/w/try","presence":"gone","why":null,"next":"ccwuji folder remove /w/try --force --actor <name>"}"#,
        ),
        (
            "/w/far", FolderKind::Request, SkipKind::Unreachable { why: "not mounted".into() },
            "/w/far was not measured: it cannot be reached: not mounted; next: reach the volume it was on, then repeat",
            r#"{"path":"/w/far","presence":"unreachable","why":"not mounted","next":"reach the volume it was on, then repeat"}"#,
        ),
        (
            "/w/far", FolderKind::Request,
            SkipKind::Unreachable { why: "\u{FDD0}/v/a b\u{FDD1} not mounted".into() },
            "/w/far was not measured: it cannot be reached: \u{FDD0}/v/a b\u{FDD1} not mounted; next: reach the volume it was on, then repeat",
            r#"{"path":"/w/far","presence":"unreachable","why":"/v/a b not mounted","next":"reach the volume it was on, then repeat"}"#,
        ),
        (
            "/w/lock", FolderKind::Request, SkipKind::Unreadable { why: "denied".into() },
            "/w/lock was not measured: it cannot be read: denied; next: make /w/lock readable by this user, then repeat ccwuji disk --actor <name>",
            r#"{"path":"/w/lock","presence":"unreadable","why":"denied","next":"make /w/lock readable by this user, then repeat ccwuji disk --actor <name>"}"#,
        ),
        (
            "/w/a b", FolderKind::Request, gone().kind,
            "/w/a b was not measured: its folder is gone; next: ccwuji folder remove \u{FDD0}/w/a b\u{FDD1} --actor <name>",
            r#"{"path":"/w/a b","presence":"gone","why":null,"next":"ccwuji folder remove /w/a b --actor <name>"}"#,
        ),
    ] {
        let mut folder = gone();
        folder.path = path.into();
        let ListedRecord::Folder(record) = &mut folder.record else { panic!("{path}: gone() is a request folder") };
        record.kind = kind;
        folder.kind = skip;
        assert_eq!(skipped_entry(&folder), (line.into(), json.into()), "{path}");
    }
}
