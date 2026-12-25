// codechi:test rit
//! Receipt conflicts through the squash and would-merge commands.
use crate::{json::{check, Value}, support::{raw, write_fixture_rule, Fixture, ZoneConfig, ZONE}};
use wuji_api::{GitRefs, GitRepo};

fn receipt_base() -> (Fixture, wuji_types::Oid) {
    let f = Fixture::new();
    let mut config = f.init_args.clone();
    config.root_files.push("check.receipt".into());
    write_fixture_rule(f.git.repo(), &config, &["--require-none", "--receipts", "check.receipt"]).unwrap();
    raw(&f.git, &["checkout", "-q", "--detach"]);
    let base = f.commit(&f.base, &[("check.receipt", b"base\n")], "receipt base\n");
    raw(&f.git, &["update-ref", "refs/heads/main", base.as_str()]);
    raw(&f.git, &["update-ref", "refs/heads/integration", base.as_str()]);
    (f, base)
}

#[test]
fn squash_settles_receipt_to_origin() {
    let (f, base) = receipt_base();
    let zone = f.commit(&base, &[("check.receipt", b"zone\n")], "zone receipt\n");
    let origin = f.commit(&base, &[("check.receipt", b"origin\n")], "origin receipt\n");
    raw(&f.git, &["update-ref", ZONE, zone.as_str()]);
    raw(&f.git, &["update-ref", "refs/heads/main", origin.as_str()]);

    let output = f.command(f.git.repo(), &["--json", "--actor", "receipt-test", "squash", "core"]).output().unwrap();
    let report = check(output, "squash", 0, "squashed");
    assert_eq!(report.strings("settled"), &["check.receipt"]);
    assert_eq!(raw(&f.git, &["show", &format!("{}:check.receipt", report.text("commit"))]), b"origin\n");
    raw(&f.git, &["update-ref", "-d", "refs/wuji/squash/core"]);
    let output = f.command(f.git.repo(), &["--actor", "receipt-test", "squash", "core"]).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(String::from_utf8(output.stdout).unwrap().lines().any(|line| line == "settled 1 receipt paths to origin"));
}

#[test]
fn would_merge_settles_receipt_to_integration() {
    let (f, base) = receipt_base();
    let zone = f.commit(&base, &[("check.receipt", b"zone\n")], "zone receipt\n");
    raw(&f.git, &["update-ref", ZONE, zone.as_str()]);
    let squash = check(f.command(f.git.repo(), &["--json", "--actor", "receipt-test", "squash", "core"]).output().unwrap(),
        "squash", 0, "squashed");
    let integration = f.commit(&base, &[("check.receipt", b"integration\n")], "integration receipt\n");
    raw(&f.git, &["update-ref", "refs/heads/integration", integration.as_str()]);

    let words = ["--json", "--actor", "receipt-test", "would-merge", squash.text("commit")];
    let output = f.command(f.git.repo(), &words).output().unwrap();
    let report = check(output, "would-merge", 0, "merges");
    assert_eq!(report.strings("settled"), &["check.receipt"]);
    let output = f.command(f.git.repo(), &["--actor", "receipt-test", "would-merge", squash.text("commit")]).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(String::from_utf8(output.stdout).unwrap().lines().any(|line| line == "settled 1 receipt paths to integration"));
}

fn rule(f: &Fixture, receipts: bool) {
    let mut config = f.init_args.clone();
    config.root_files.push("check.receipt".into());
    config.zones.insert("peer".into(), ZoneConfig { paths: vec!["src".into(), "sub".into()] });
    // receipt_base stored a receipts list, and an init repeated without a receipts flag keeps it (SPEC-cli 01).
    let flags: &[&str] =
        if receipts { &["--require-none", "--receipts", "check.receipt"] } else { &["--require-none", "--receipts-none"] };
    write_fixture_rule(f.git.repo(), &config, flags).unwrap();
}

fn run(f: &Fixture, args: &[&str]) -> std::process::Output {
    f.command(f.git.repo(), args).output().unwrap()
}

fn would_merge_with_case(receipts: bool) {
    let (f, base) = receipt_base();
    rule(&f, receipts);
    let core = f.commit(&base, &[("check.receipt", b"core\n")], "core receipt\n");
    let peer = f.commit(&base, &[("check.receipt", b"peer\n")], "peer receipt\n");
    raw(&f.git, &["update-ref", ZONE, core.as_str()]);
    raw(&f.git, &["update-ref", "refs/heads/zone/peer", peer.as_str()]);
    let a = check(run(&f, &["--json", "--actor", "receipt-test", "squash", "core"]), "squash", 0, "squashed");
    let b = check(run(&f, &["--json", "--actor", "receipt-test", "squash", "peer"]), "squash", 0, "squashed");
    let args = ["--actor", "receipt-test", "would-merge", a.text("commit"), "--with", b.text("commit")];
    let mut json = vec!["--json"]; json.extend(args);
    if !receipts {
        let report = check(run(&f, &json), "would-merge", 1, "conflict");
        assert_eq!(report.strings("files"), &["check.receipt"]);
        assert!(report.object("step").contains(&("number".into(), Value::Number(2))));
        return;
    }
    let report = check(run(&f, &json), "would-merge", 0, "merges");
    assert_eq!(report.strings("settled"), &["check.receipt"]);
    let out = run(&f, &args);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let line = "settled 1 receipt paths to integration, then each step's result";
    assert!(String::from_utf8(out.stdout).unwrap().lines().any(|s| s == line));
}

fn after_publish_case(receipts: bool, json: bool) {
    let (f, base) = receipt_base();
    // ccwuji locks the folders it makes; git removes a locked worktree only once it is unlocked.
    for folder in [&f.request, &f.zone] {
        raw(&f.git, &["worktree", "unlock", folder.to_str().unwrap()]);
        raw(&f.git, &["worktree", "remove", folder.to_str().unwrap()]);
    }
    rule(&f, receipts);
    let core = f.commit(&base, &[("check.receipt", b"origin\n")], "published receipt\n");
    let peer = f.commit(&base, &[("check.receipt", b"peer\n")], "peer receipt\n");
    raw(&f.git, &["update-ref", ZONE, core.as_str()]);
    raw(&f.git, &["update-ref", "refs/heads/zone/peer", peer.as_str()]);
    let squash = check(run(&f, &["--json", "--actor", "receipt-test", "squash", "core"]), "squash", 0, "squashed");
    check(run(&f, &["--json", "--actor", "receipt-test", "land", squash.text("commit")]), "land", 0, "landed");
    check(run(&f, &["--json", "--actor", "receipt-test", "publish", "--no-push"]), "publish", 0, "published");
    let args = ["--actor", "receipt-test", "after-publish", "core", "--move", "peer"];
    if !json {
        let out = run(&f, &args);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        let line = "settled 1 receipt paths to origin, then each replayed commit, in zone peer";
        assert!(String::from_utf8(out.stdout).unwrap().lines().any(|s| s == line));
    } else {
        let mut words = vec!["--json"]; words.extend(args);
        let report = check(run(&f, &words), "after-publish", 0, "after-published");
        if receipts {
            assert!(report.strings("moved").contains(&"peer".to_string()));
            // Every zone moved has its own list, empty when nothing settled (SPEC-land 05).
            let settled = [("core".into(), Value::Texts(vec![])), ("peer".into(), Value::Texts(vec!["check.receipt".into()]))];
            assert_eq!(report.object("settled"), &settled);
        } else {
            assert_eq!(report.strings("conflicted"), &["peer"]);
        }
    }
    let tip = f.git.read_ref("refs/heads/zone/peer").unwrap().unwrap();
    if receipts {
        assert_ne!(tip, peer);
        assert_eq!(f.blob(&tip, "check.receipt"), b"origin\n");
    } else { assert_eq!(tip, peer); }
}

fn squash_without_case(receipts: bool, json: bool) {
    let (f, base) = receipt_base();
    rule(&f, receipts);
    let first = f.commit(&base, &[("src/first", b"first\n")], "first\n\nWuji-Request: r1\n");
    let held = f.commit(&first, &[("check.receipt", b"held\n")], "held\n\nWuji-Request: r2\n");
    let last = f.commit(&held, &[("check.receipt", b"last\n")], "last\n\nWuji-Request: r3\n");
    raw(&f.git, &["update-ref", ZONE, last.as_str()]);
    let args = ["--actor", "receipt-test", "squash", "core", "--without", "r2"];
    if !json {
        let out = run(&f, &args);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        let line = "settled 1 receipt paths to the reordered zone tip, then origin";
        assert!(String::from_utf8(out.stdout).unwrap().lines().any(|s| s == line));
        return;
    }
    let mut words = vec!["--json"]; words.extend(args);
    if receipts {
        let report = check(run(&f, &words), "squash", 0, "squashed");
        assert_eq!(report.strings("settled"), &["check.receipt"]);
        assert!(!report.is_null("zone_move"));
    } else {
        let report = check(run(&f, &words), "squash", 1, "conflict");
        assert_eq!(report.text("request"), "r3");
        assert!(report.lines().contains("check.receipt"));
        assert_eq!(f.git.read_ref(ZONE).unwrap(), Some(last));
    }
}

macro_rules! receipt_rows {
    ($($name:ident => $case:ident($($arg:expr),*)),* $(,)?) => {$ (
        #[test] fn $name() { $case($($arg),*); }
    )*};
}
receipt_rows! {
    would_merge_with_control => would_merge_with_case(false),
    would_merge_with_receipts => would_merge_with_case(true),
    after_publish_control => after_publish_case(false, true),
    after_publish_receipts_json => after_publish_case(true, true),
    after_publish_receipts_text => after_publish_case(true, false),
    squash_without_control => squash_without_case(false, true),
    squash_without_receipts_json => squash_without_case(true, true),
    squash_without_receipts_text => squash_without_case(true, false),
}
