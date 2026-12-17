// codechi:test rit
use crate::fixture::*;
use land::{is_request_squash, SquashAnswer, SquashRequestAnswer};
use std::path::PathBuf;

#[test]
fn unjoined_request_is_squashed_without_moving_other_refs() {
    let fx = Fixture::new();
    let zone = fx.commit(&fx.base, &[("base", "base\n"), ("zone", "zone\n")], "zone work", "other");
    fx.set_ref(ZONE_REF, &zone);
    let zone_squash = fx.zone_squash();
    let request = fx.commit(&fx.base, &[("base", "base\n"), ("docs", "docs\n")], "docs work", REQUEST);
    fx.set_ref(REQUEST_REF, &request);
    let squashed = fx.made();
    assert_eq!(fx.get(ZONE_REF), Some(zone));
    assert_eq!(fx.get(SQUASH_REF), Some(zone_squash.commit.clone()));
    assert_eq!(fx.get(REQUEST_REF), Some(request.clone()));
    assert_eq!(fx.get(REQUEST_SQUASH_REF), Some(squashed.commit.clone()));
    assert_eq!(squashed.source, request.clone());
    assert_eq!(squashed.requests, vec!["docs"]);
    assert_eq!(fx.files(&squashed.commit), ["base", "docs"]);
    let info = fx.git.commit_info(&squashed.commit).unwrap();
    assert_eq!(info.parents, vec![fx.base.clone()]);
    let expected = format!("Wuji-Change-Id: {}\nWuji-Zone: land\nWuji-Squash-Of: {}\nWuji-Squash-Request: docs", squashed.change_id, request);
    assert!(info.message.trim_end().ends_with(&expected));
    assert!(is_request_squash(&info.message));
    assert!(!is_request_squash(&fx.git.commit_info(&zone_squash.commit).unwrap().message));
    let log = String::from_utf8(fx.log().unwrap()).unwrap();
    assert_eq!(log.lines().filter(|line| line.contains("\"kind\":\"land-squash-request\"") && line.contains("\"phase\":\"done\"")).count(), 1);
}

#[test]
fn joined_request_selects_only_its_zone_commits() {
    let fx = Fixture::new();
    let docs = fx.commit(&fx.base, &[("base", "base\n"), ("docs", "docs\n")], "docs work", REQUEST);
    let other = fx.commit(&docs, &[("base", "base\n"), ("docs", "docs\n"), ("other", "other\n")], "other work", "other");
    fx.set_ref(ZONE_REF, &other);
    fx.set_ref(REQUEST_REF, &docs);
    let squashed = fx.made();
    assert_eq!(squashed.source, docs);
    assert_eq!(squashed.requests, vec!["docs"]);
    assert_eq!(fx.files(&squashed.commit), ["base", "docs"]);
    assert_eq!(fx.git.commit_info(&squashed.commit).unwrap().parents, vec![fx.base.clone()]);
    assert_eq!(fx.get(ZONE_REF), Some(other));
}

#[test]
fn range_starts_at_the_record_base_after_the_zone_moved_off_the_request_line() {
    let fx = Fixture::new();
    let zone = fx.commit(&fx.base, &[("base", "base\n"), ("zone", "zone\n")], "zone work", "other");
    let first = fx.commit(&zone, &[("base", "base\n"), ("zone", "zone\n"), ("first", "first\n")], "first work", REQUEST);
    fx.set_ref(ZONE_REF, &first);
    let origin = fx.commit(&fx.base, &[("base", "base\n"), ("zone", "zone\n"), ("first", "first\n")], "published", "other");
    fx.set_ref("refs/heads/main", &origin);
    fx.set_ref(ZONE_REF, &origin);
    let second = fx.commit(&first, &[("base", "base\n"), ("zone", "zone\n"), ("first", "first\n"), ("second", "second\n")], "second work", REQUEST);
    fx.set_ref(REQUEST_REF, &second);
    let squashed = match fx.request_squash_from(&zone) {
        SquashRequestAnswer::Squashed(SquashAnswer::Made(s)) => s,
        other => panic!("expected Made: {other:?}"),
    };
    assert_eq!(squashed.source, second);
    assert_eq!(fx.files(&squashed.commit), ["base", "first", "second", "zone"]);
    for (path, contents) in [("base", "base"), ("first", "first"), ("second", "second"), ("zone", "zone")] {
        assert_eq!(fx.run(&["show", &format!("{}:{path}", squashed.commit)]), contents);
    }
    let info = fx.git.commit_info(&squashed.commit).unwrap();
    assert_eq!(info.parents, vec![origin]);
    assert_eq!(info.message.lines().filter(|line| line.starts_with("- docs:")).collect::<Vec<_>>(), ["- docs: first work; second work"]);
}

#[test]
fn request_depending_on_unpublished_zone_work_conflicts_without_moves() {
    let fx = Fixture::new();
    let zone = fx.commit(&fx.base, &[("base", "zone\n")], "zone work", "other");
    let request = fx.commit(&zone, &[("base", "request\n")], "docs work", REQUEST);
    fx.set_ref(ZONE_REF, &zone);
    fx.set_ref(REQUEST_REF, &request);
    let refs = fx.snapshot();
    let log = fx.log();
    assert_eq!(fx.request_squash_from(&zone), SquashRequestAnswer::ReplayConflicted { commit: request, files: vec![PathBuf::from("base")] });
    assert_eq!(fx.snapshot(), refs);
    assert_eq!(fx.get(REQUEST_SQUASH_REF), None);
    assert_eq!(fx.log(), log);
}

#[test]
fn repeat_is_same_without_an_op() {
    let fx = Fixture::new();
    let request = fx.commit(&fx.base, &[("base", "base\n"), ("docs", "one\n")], "first", REQUEST);
    fx.set_ref(REQUEST_REF, &request);
    let first = fx.made();
    let refs = fx.snapshot();
    let log = fx.log();
    assert_eq!(fx.request_squash(), SquashRequestAnswer::Squashed(SquashAnswer::Same(first)));
    assert_eq!(fx.snapshot(), refs);
    assert_eq!(fx.log(), log);
}

#[test]
fn resquash_after_save_keeps_change_id() {
    let fx = Fixture::new();
    let first = fx.commit(&fx.base, &[("base", "base\n"), ("docs", "one\n")], "first", REQUEST);
    fx.set_ref(REQUEST_REF, &first);
    let old = fx.made();
    let second = fx.commit(&first, &[("base", "base\n"), ("docs", "two\n")], "second", REQUEST);
    fx.set_ref(REQUEST_REF, &second);
    let new = fx.made();
    assert_eq!(new.change_id, old.change_id);
    assert_ne!(new.commit, old.commit);
    assert_eq!(new.source, second);
    assert_eq!(fx.get(REQUEST_SQUASH_REF), Some(new.commit));
}
