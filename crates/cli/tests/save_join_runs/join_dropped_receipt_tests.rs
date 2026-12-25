// codechi:test rit
use crate::support::{oid, raw, write_fixture_rule, Fixture, REQUEST, ZONE};
use wuji_api::{GitObjects, GitRepo};

fn join_dropped_receipt_case(zone_removes: bool, next_verb: &str) {
    let f = Fixture::new();
    let mut config = f.init_args.clone();
    config.root_files.push("validation/jin/r1.json".into());
    write_fixture_rule(f.git.repo(), &config, &["--require-none", "--receipts", "validation/jin/**"]).unwrap();
    let path = "validation/jin/r1.json";
    let base = f.commit(&f.base, &[(path, b"base\n")], "receipt base\n");
    let code = f.commit(&base, &[("src/work", b"request work\n")], "request code\n");
    let receipt = f.commit(&code, &[(path, if zone_removes { b"request\n" } else { b"same\n" })], "request receipt\n");
    let zone = f.commit(&base, &[("src/upstream", b"zone work\n"), (path, b"same\n")], "zone work\n");
    let zone = if zone_removes {
        raw(&f.git, &["checkout", "--detach", zone.as_str()]);
        raw(&f.git, &["rm", "--", path]);
        raw(&f.git, &["commit", "-qm", "zone removes receipt"]);
        oid(&raw(&f.git, &["rev-parse", "HEAD"]))
    } else { zone };
    raw(&f.git, &["update-ref", REQUEST, receipt.as_str()]);
    raw(&f.local(), &["checkout", "--force", "req/core/task"]);
    raw(&f.git, &["update-ref", ZONE, zone.as_str()]);
    f.report(&["--json", "need", "validation/jin"], "need", 0, "needed");

    f.report(&["--json", "join"], "join", 0, "rebased");
    let rebased = f.head();
    assert_eq!(f.git.commit_info(&rebased).unwrap().parents, vec![zone.clone()], "receipt-only commit was dropped");
    assert_eq!(f.blob(&rebased, "src/work"), b"request work\n");
    assert_ne!(rebased, receipt);
    f.write(path, b"rerun\n");
    match next_verb {
        "save" => { f.report(&["--json", "save", "Save rerun receipt", "--path", path], "save", 0, "saved"); }
        "join" => { f.report(&["--json", "join"], "join", 0, "joined"); }
        _ => unreachable!(),
    }
    assert_eq!(f.blob(&f.head(), path), b"rerun\n");
    assert_eq!(f.git.commit_info(&f.head()).unwrap().parents, vec![rebased.clone()]);
    assert_eq!(f.status().text("base"), zone.as_str());
}

macro_rules! rows {
    ($($name:ident => ($removed:expr, $verb:expr)),* $(,)?) => {$ (#[test] fn $name() { join_dropped_receipt_case($removed, $verb); })*};
}
rows! {
    join_dropped_receipt_zone_removed_receipt_save => (true, "save"),
    join_dropped_receipt_zone_removed_receipt_join => (true, "join"),
    join_dropped_receipt_zone_same_receipt_save => (false, "save"),
}
