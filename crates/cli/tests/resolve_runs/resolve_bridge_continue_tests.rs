// codechi:test zit
use crate::{json, objects::{rebase_records, set_request, set_zone}, paused::Paused, support::{oid, raw, stdin, Fixture}};
use std::fs;
use testkit::raw_git;
use wuji_api::{GitObjects, GitRepo};
use wuji_types::Oid;

struct Bridge {
    paused: Paused,
    line: Oid,
    partner_one: Oid,
    partner_two: Oid,
    bridge: Oid,
    tip: Oid,
}

impl Bridge {
    fn new(conflict_again: bool) -> Self {
        let f = Fixture::new();
        let bad = f.save_topic();
        let base = f.base.clone();
        let second: &[u8] = if conflict_again { b"request second\n" } else { b"keep\n" };
        let line = f.commit(&bad, &[("sub/keep", second), ("src/line", b"line\n")], "line\n");
        let partner_one = f.commit(&base, &[("src/partner", b"one\n")], "partner one\n");
        let partner_two = f.commit(&partner_one, &[("src/partner", b"two\n")], "partner two\n");
        let tree = f.git.commit_info(&line).unwrap().tree;
        let bridge = oid(&raw_git(f.git.repo(), &[
            "commit-tree", tree.as_str(), "-p", line.as_str(), "-p", partner_two.as_str(),
        ], &stdin(b"bridge\n")).stdout);
        let tip = f.commit(&bridge, &[("src/last", b"last\n")], "last\n");
        set_request(&f, &tip);
        let zone = f.commit(&base, &[("src/file", b"zone work\n"), ("sub/keep", b"zone second\n")], "zone\n");
        set_zone(&f, &zone);
        let paused = Paused::start(f, &base, &bad);
        Self { paused, line, partner_one, partner_two, bridge, tip }
    }

    fn legacy_state(&self, off_line: bool) {
        let text = String::from_utf8(self.paused.state_bytes()).unwrap();
        let state: serde_json::Value = serde_json::from_str(&text).unwrap();
        let old = format!("\"remaining\":{}", serde_json::to_string(&state["remaining"]).unwrap());
        let new = format!("\"remaining\":{}", serde_json::to_string(&[
            self.line.as_str(), self.partner_one.as_str(), self.partner_two.as_str(),
            self.bridge.as_str(), self.tip.as_str()
        ]).unwrap());
        let mut updated = text.replacen(&old, &new, 1);
        assert_ne!(updated, text);
        if off_line {
            let old = format!("\"commit\":{}", serde_json::to_string(&state["commit"]).unwrap());
            let new = format!("\"commit\":\"{}\"", self.partner_two.as_str());
            let next = updated.replacen(&old, &new, 1);
            assert_ne!(next, updated);
            updated = next;
        }
        fs::write(&self.paused.state, updated).unwrap();
    }
}

fn resolve_bridge_continue(conflict_again: bool, legacy: bool) {
    let b = Bridge::new(conflict_again);
    b.paused.first();
    if legacy { b.legacy_state(false); }
    let f = &b.paused.f;
    f.write("src/file", b"chosen resolution\n");
    let (exit, outcome) = if conflict_again { (1, "conflicted") } else { (0, "rebased") };
    let output = f.app(&["--json", "resolve"]);
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let report = json::check(output, "resolve", exit, outcome);
    if legacy {
        let expected = [&b.partner_one, &b.partner_two].map(|id| format!(
            "{} not replayed: a bridge merge keeps it as a partner's commit", &id.as_str()[..12]
        ));
        assert_eq!(&report.strings("lines")[..2], &expected);
        assert_eq!(report.strings("not_replayed"), &[b.partner_one.to_string(), b.partner_two.to_string()]);
    } else {
        assert!(value.get("not_replayed").is_none());
        assert!(!report.strings("lines").iter().any(|line| line.contains("not replayed:")));
    }
    if conflict_again {
        assert_eq!(report.text("commit"), b.line.as_str());
        assert!(rebase_records(f).is_empty());
        b.paused.assert_unmoved();
    } else {
        let subjects = String::from_utf8(raw(&f.git, &["log", "--first-parent", "--format=%s", f.head().as_str()])).unwrap();
        assert!(!subjects.lines().any(|subject| subject == "partner one" || subject == "partner two"));
        let last = f.git.commit_info(&f.head()).unwrap();
        let replayed_bridge = f.git.commit_info(&last.parents[0]).unwrap();
        assert_eq!(replayed_bridge.parents[1], b.partner_two);
    }
}

macro_rules! rows {
    ($($name:ident => ($conflict:expr, $legacy:expr)),* $(,)?) => {
        $(#[test] fn $name() { resolve_bridge_continue($conflict, $legacy); })*
    };
}
rows! {
    resolve_bridge_continue_rebased => (false, true),
    resolve_bridge_continue_conflicted => (true, true),
    resolve_bridge_continue_without_omissions => (false, false),
}

#[test]
fn resolve_bridge_continue_move_refusal_lists_not_replayed_first() {
    let b = Bridge::new(false);
    b.paused.first();
    b.legacy_state(false);
    let f = &b.paused.f;
    f.write("src/file", b"chosen resolution\n");
    f.write("sub/keep", b"local obstruction must survive\n");
    let report = f.report(&["--json", "resolve"], "resolve", 3, "refused");
    let expected = [&b.partner_one, &b.partner_two].map(|id| format!(
        "{} not replayed: a bridge merge keeps it as a partner's commit", &id.as_str()[..12]
    ));
    assert_eq!(&report.strings("lines")[..2], &expected);
    assert!(report.strings("lines").contains(&"  sub/keep".to_string()));
    assert_eq!(report.strings("not_replayed"), &[b.partner_one.to_string(), b.partner_two.to_string()]);
    assert_eq!(report.text("owner"), "this request's folder");
    assert_eq!(report.text("next"), "put those files back to the folder's version, then ccwuji join");
    assert_eq!(fs::read(f.request.join("sub/keep")).unwrap(), b"local obstruction must survive\n");
}

#[test]
fn resolve_bridge_continue_refuses_a_partner_pause_without_changes() {
    let b = Bridge::new(false);
    b.paused.first();
    b.legacy_state(true);
    let f = &b.paused.f;
    f.write("src/file", b"chosen resolution\n");
    f.write("src/local-only", b"untracked work\n");
    json::read(f.app(&["--json", "--actor", "harness", "snapshot"]), "snapshot", 0);
    let refs = raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    let state = b.paused.state_bytes();
    let paths = ["root.txt", "src/file", "src/line", "src/last", "src/local-only", "sub/keep"];
    let files = paths.map(|path| fs::read(f.request.join(path)).unwrap());
    let output = f.app(&["--json", "resolve"]);
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let report = json::check(output, "resolve", 3, "refused");
    assert_eq!(report.text("owner"), "this request");
    assert_eq!(report.text("next"), format!(
        "put src/file back as {} has them (remove those it lacks), remove {} by hand, then ccwuji join",
        &b.tip.as_str()[..12], b.paused.state.display()
    ));
    assert_eq!(value["fresh_replay"]["tip"], b.tip.as_str());
    assert_eq!(value["fresh_replay"]["files"], serde_json::json!(["src/file"]));
    assert_eq!(value["fresh_replay"]["state"], b.paused.state.to_str().unwrap());
    assert!(report.strings("lines").contains(&format!(
        "{} is a partner's commit a bridge merge keeps, so its resolution is not replayed", &b.partner_two.as_str()[..12]
    )));
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs);
    assert_eq!(b.paused.state_bytes(), state);
    assert_eq!(paths.map(|path| fs::read(f.request.join(path)).unwrap()), files);
    b.paused.assert_unmoved();
}
