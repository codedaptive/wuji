// codechi:test rit
use crate::{json, support::{raw, write_fixture_rule, Fixture, ZONE}};
use std::fs;
use wuji_api::GitRepo;

fn join_move_receipts_case(pattern: &str, overwritten: bool) {
    let f = Fixture::new();
    write_fixture_rule(f.git.repo(), &f.init_args, &["--require-none", "--receipts", pattern]).unwrap();
    let path = "src/d/out";
    let zone = f.commit(&f.base, &[(path, b"zone output\n")], "zone output\n");
    raw(&f.git, &["update-ref", ZONE, zone.as_str()]);
    f.write("src/file", b"request work\n");
    f.write(path, b"local output\n");

    let output = f.app(&["--json", "join"]);
    if overwritten {
        assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stdout));
        assert_eq!(fs::read(f.request.join(path)).unwrap(), b"zone output\n");
        assert!(!f.local().git_dir(&f.request).unwrap().join("wuji-join.json").exists());
    } else {
        let report = json::check(output, "join", 3, "refused");
        assert!(report.strings("lines").contains(&"  src/d/out".into()));
        assert_eq!(report.text("owner"), "this request's folder");
        assert_eq!(report.text("next"), "move those files out of the way, then ccwuji join");
        assert_eq!(fs::read(f.request.join(path)).unwrap(), b"local output\n");
    }
}

fn join_move_receipts_pending_case(first: &str) {
    let f = Fixture::new();
    write_fixture_rule(f.git.repo(), &f.init_args, &["--require-none", "--receipts", "src/d/receipts/**"]).unwrap();
    let receipt = "src/d/receipts/run.json";
    let zone = f.commit(&f.base, &[("src/d/block", b"zone block\n"), (receipt, b"zone receipt\n")], "zone output\n");
    raw(&f.git, &["update-ref", ZONE, zone.as_str()]);
    f.write("src/file", b"request work\n");
    f.write("src/d/block", b"local obstruction\n");
    let stalled = f.report(&["--json", "join"], "join", 3, "refused");
    assert!(stalled.strings("lines").contains(&"  src/d/block".into()));
    fs::rename(f.request.join("src/d/block"), f.root.join("held-block")).unwrap();
    f.write(receipt, b"local receipt\n");

    let (first_args, second_args): (&[&str], &[&str]) = if first == "save" {
        (&["save", "Save after stalled move"], &["join"])
    } else {
        (&["join"], &["save", "Save after stalled move"])
    };
    let output = f.app(first_args);
    assert_eq!(output.status.code(), Some(0), "{first}: {}", String::from_utf8_lossy(&output.stdout));
    let output = f.app(second_args);
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stdout));
    assert_eq!(fs::read(f.request.join(receipt)).unwrap(), b"zone receipt\n");
}

macro_rules! rows {
    ($($name:ident => $case:ident($($arg:expr),*)),* $(,)?) => {
        $(#[test] fn $name() { $case($($arg),*); })*
    };
}
rows! {
    join_move_receipts_matching => join_move_receipts_case("src/d/**", true),
    join_move_receipts_nonmatching => join_move_receipts_case("src/other/**", false),
    join_move_receipts_pending_save => join_move_receipts_pending_case("save"),
    join_move_receipts_pending_join => join_move_receipts_pending_case("join"),
}
