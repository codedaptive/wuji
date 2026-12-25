// codechi:test rit
//! Resolved land and publish through the CLI in disposable repositories.
use super::fixture::{Landing, NO_EVIDENCE};
use crate::{json::{check, Value}, support::raw};
use wuji_api::GitObjects;
use wuji_types::Oid;

fn land(s: &Landing, commit: &Oid, resolution: &Oid, exit: i32, outcome: &str) -> crate::json::Report {
    check(s.command("land", Some(commit.as_str())).args(["--resolution", resolution.as_str()]).output().unwrap(), "land", exit, outcome)
}

#[test]
fn resolution_landed_and_repeated_without_another_op() {
    let s = Landing::new(true);
    let (origin, resolution) = s.conflict_resolution(false);
    let r = land(&s, &s.squash.commit, &resolution, 0, "landed");
    let tip = s.tip();
    let id = s.squash.change_id.as_str();
    let commit = s.squash.commit.as_str();
    let lines = [format!("landed change {id} (commit {commit}): integration is at {tip}"),
        format!("landed on the resolution {resolution}"),
        format!("moved the integration folder {} to {tip}", s.folder.display()), NO_EVIDENCE.to_string()];
    assert_eq!(r.strings("lines"), &lines);
    assert_eq!(r.text("resolution"), resolution.as_str());
    assert_eq!(r.text("integration"), tip.as_str());
    assert_eq!(r.text("commit"), commit);
    assert_eq!(r.text("change_id"), id);
    assert_eq!(r.strings("batch"), &[id]);
    assert_eq!(r.text("folder"), s.folder.to_str().unwrap());
    let info = s.f.git.commit_info(&tip).unwrap();
    assert_eq!(info.tree, s.f.git.commit_info(&resolution).unwrap().tree);
    assert_eq!(info.parents, vec![origin, s.squash.commit.clone()]);
    s.assert_clean_at(&tip, b"resolved\n");
    let before = s.observe();
    let repeat = land(&s, &s.squash.commit, &resolution, 0, "landed");
    assert_eq!(repeat.strings("lines"), &lines);
    assert_eq!(repeat.text("resolution"), resolution.as_str());
    assert_eq!(repeat.text("integration"), tip.as_str());
    assert_eq!(s.observe(), before);
}

#[test]
fn resolution_not_conflicted_for_fast_forward_and_clean_merge() {
    for clean_merge in [false, true] {
        let s = Landing::without_remote(false);
        let resolution = if clean_merge {
            let origin = s.f.commit(&s.f.base, &[("src/upstream", b"upstream\n")], "upstream\n");
            raw(&s.f.git, &["update-ref", "refs/heads/main", origin.as_str()]);
            raw(&s.f.git, &["update-ref", "refs/heads/integration", origin.as_str()]);
            origin
        } else { s.f.base.clone() };
        let before = s.observe();
        let r = land(&s, &s.squash.commit, &resolution, 3, "not-conflicted");
        let commit = s.squash.commit.as_str();
        assert_eq!(r.strings("lines"), &[format!("{commit} lands without a conflict, so it takes no resolution; nothing was landed"), NO_EVIDENCE.to_string()]);
        assert_eq!(r.text("next"), format!("ccwuji land {commit} --actor <name>"));
        assert_eq!(r.text("change_id"), s.squash.change_id.as_str());
        assert_eq!(r.text("commit"), commit);
        assert_eq!(r.text("resolution"), resolution.as_str());
        assert_eq!(s.observe(), before, "clean_merge={clean_merge}");
    }
}

#[test]
fn resolution_outside_conflicts_leaves_state_unchanged() {
    let s = Landing::without_remote(true);
    let (_, resolution) = s.conflict_resolution(true);
    let before = s.observe();
    let r = land(&s, &s.squash.commit, &resolution, 3, "outside-conflicts");
    assert_eq!(r.strings("lines"), &[format!("the resolution {resolution} differs from the landing merge outside its conflicted files, at extra.txt; nothing was landed"), NO_EVIDENCE.to_string()]);
    assert_eq!(r.strings("paths"), &["extra.txt"]);
    assert_eq!(r.text("owner"), "whoever made the resolution");
    assert_eq!(r.text("next"), format!("make the resolution from the landing merge, changing only its conflicted files, then ccwuji land {} --resolution <commit> --actor <name>", s.squash.commit));
    assert_eq!(s.observe(), before);
}

#[test]
fn resolution_missing_evidence_matches_plain_land() {
    let s = Landing::without_remote(true);
    let (_, resolution) = s.conflict_resolution(false);
    s.rule(&["--require-land", "approval"]);
    let before = s.observe();
    let plain = s.run("land", Some(s.squash.commit.as_str()), 3, "evidence-missing");
    let r = land(&s, &s.squash.commit, &resolution, 3, "evidence-missing");
    assert_eq!(r.strings("lines"), plain.strings("lines"));
    assert_eq!(r.strings("missing"), &["approval"]);
    assert_eq!(r.text("commit"), s.squash.commit.as_str());
    assert_eq!(r.text("owner"), plain.text("owner"));
    let plain_command = format!("ccwuji land {} --actor <name>", s.squash.commit);
    let prefix = plain.text("next").strip_suffix(&plain_command).expect("plain land must end with its retry command");
    assert_eq!(r.text("next"), format!("{prefix}ccwuji land {} --resolution {resolution} --actor <name>", s.squash.commit));
    assert_eq!(s.observe(), before);
}

#[test]
fn resolution_zone_in_batch_refuses_without_moving_state() {
    let s = Landing::without_remote(false);
    s.land();
    let further = s.further_core_squash();
    let before = s.observe();
    let r = land(&s, &further.commit, &s.f.base, 3, "zone-in-batch");
    let member = s.squash.change_id.as_str();
    let id = further.change_id.as_str();
    let commit = further.commit.as_str();
    assert_eq!(r.text("zone"), "core");
    assert_eq!(r.text("member"), member);
    assert_eq!(r.text("change_id"), id);
    assert_eq!(r.text("commit"), commit);
    assert_eq!(r.strings("lines"), &[format!("zone core is already in the batch as change {member}; change {id} (commit {commit}) was not landed"), "integration and the batch were not moved".to_string(), NO_EVIDENCE.to_string()]);
    assert_eq!(r.text("owner"), format!("change {member}'s landing"));
    assert_eq!(r.text("next"), format!("publish or back out the batch first (ccwuji publish --actor <name>, or ccwuji back-out --actor <name>), then ccwuji land {commit} --resolution {} --actor <name>", s.f.base));
    assert_eq!(s.observe(), before);
}

#[test]
fn resolution_busy_names_newest_batch_member_without_moving_state() {
    let s = Landing::without_remote(false);
    let peer = s.peer_squash();
    s.land();
    s.run("land", Some(peer.commit.as_str()), 0, "landed");
    let other = s.f.commit(&s.f.base, &[("src/other", b"other\n")], "other\n");
    raw(&s.f.git, &["update-ref", "refs/heads/integration", other.as_str()]);
    let before = s.observe();
    let r = land(&s, &s.squash.commit, &s.f.base, 4, "busy");
    assert_eq!(r.text("busy_with"), peer.change_id.as_str());
    assert_eq!(r.text("next"), format!("finish that landing first (ccwuji publish --actor <name>, or ccwuji back-out --actor <name>), then ccwuji land {} --resolution {} --actor <name>", s.squash.commit, s.f.base));
    assert_eq!(s.observe(), before);
}

#[test]
fn resolution_usage_requires_exactly_one_commit() {
    for duplicate in [false, true] {
        let s = Landing::without_remote(false);
        let (_, resolution) = s.conflict_resolution(false);
        land(&s, &s.squash.commit, &resolution, 0, "landed");
        let before = s.observe();
        let mut command = s.command("land", Some(s.squash.commit.as_str()));
        command.arg("--resolution");
        if duplicate { command.args([s.f.base.as_str(), "--resolution", s.f.base.as_str()]); }
        let output = command.output().unwrap();
        assert_eq!(output.status.code(), Some(2), "duplicate={duplicate}");
        assert_eq!(s.observe(), before);
    }
}

#[test]
fn resolution_publish_lists_resolutions_and_plain_publish_lists_none() {
    for resolved in [false, true] {
        let s = Landing::new(false);
        let resolution = if resolved {
            let (_, resolution) = s.conflict_resolution(false);
            s.kit_land_resolution(&resolution);
            Some(resolution)
        } else { s.kit_land(); None };
        let r = s.run("publish", None, 0, "published");
        if let Some(resolution) = resolution {
            assert_eq!(r.strings("lines")[1], "the landing state and the zone's squash ref are removed");
            assert_eq!(r.strings("lines")[2], format!("{} was landed on the resolution {resolution}", s.squash.change_id));
            let items = r.items("resolutions");
            assert_eq!(items.len(), 1);
            let Value::Object(fields) = &items[0] else { panic!("expected a resolution object") };
            assert_eq!(fields.len(), 2);
            assert!(fields.contains(&("change_id".into(), Value::Text(s.squash.change_id.to_string()))));
            assert!(fields.contains(&("commit".into(), Value::Text(resolution.to_string()))));
        } else { assert!(r.strings("resolutions").is_empty()); }
    }
}
