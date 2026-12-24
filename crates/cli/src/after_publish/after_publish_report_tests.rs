// codechi:test rit
//! after_publish_report: each zone's move and folder lines in order; exit, outcome and owner from the folders
//! (a failed folder, then a refused pause, beat Refused, which beats a held zone, which beats Done; a folder on a
//! partner merge changes neither); next from the parts that apply in their fixed order, then each zone's pause part, then a repeat after a folder part or a held
//! zone; a held zone's line, next and field; a zone found paused, a pause written and a pause refused; the fields.

use std::path::PathBuf;

use gitio::Oid;
use land::ZoneMove;
use oplog::LockRecord;
use wuji_types::OpenRequest;

use super::after_publish_report;
use crate::after_publish::{AfterPublishArgs, ZonePauseOutcome};
use crate::report::{ExitCode, OutValue, Report};
use crate::zone_folder_move::{FolderRefusal, FollowedFolder, ZoneFolderOutcome};

const OLD: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";
const NEW: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";
const TIP: &str = "9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e";
const COMMIT: &str = "3a7d1c9e5b2f8a4d6c0e9b1f7a3d5c8e2b4f6a90";

const IN_THE_WAY: &str = "move each path listed as in the way out of its zone folder, or put it back to that folder's \
                          index copy, and leave the index as it is";
const UNMERGED: &str =
    "finish or undo the merge in each zone folder whose index has unmerged entries, leaving no unmerged entry";
const NO_ZONE_COMMIT: &str = "take the staged changes out of each zone folder whose index matches no zone commit, \
                              without resetting its index to HEAD alone";
const FAILED: &str = "clear what stopped git in each zone folder that failed";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn args(published: &str, moves: &[&str]) -> AfterPublishArgs {
    AfterPublishArgs {
        published: Some(published.to_string()),
        moves: moves.iter().map(ToString::to_string).collect(),
    }
}

fn moved(zone: &str, rebase: &[&str]) -> ZoneMove {
    ZoneMove::Moved {
        zone: zone.to_string(),
        old: oid(OLD),
        new: oid(NEW),
        rebase: rebase
            .iter()
            .map(|name| OpenRequest { name: name.to_string(), base: oid(OLD), tip: oid(COMMIT) })
            .collect(),
    }
}

fn current(zone: &str) -> ZoneMove {
    ZoneMove::Current { zone: zone.to_string(), tip: oid(TIP) }
}

fn conflicted(zone: &str) -> ZoneMove {
    ZoneMove::Conflicted {
        zone: zone.to_string(),
        tip: oid(TIP),
        commit: oid(COMMIT),
        files: vec![PathBuf::from("Cargo.lock")],
    }
}

fn folder(zone: &str) -> PathBuf {
    PathBuf::from(format!("/work/zones/{zone}"))
}

fn refused(zone: &str, why: FolderRefusal) -> FollowedFolder {
    FollowedFolder::Brought(ZoneFolderOutcome::Refused { folder: folder(zone), why })
}

fn failed(zone: &str) -> FollowedFolder {
    FollowedFolder::Brought(ZoneFolderOutcome::Failed { folder: folder(zone), why: "git could not read its index".to_string() })
}

fn in_the_way() -> FolderRefusal {
    FolderRefusal::InTheWay(vec![PathBuf::from("src/a.rs")])
}

fn texts(name: &str, values: &[&str]) -> (String, OutValue) {
    (name.to_string(), OutValue::Texts(values.iter().map(ToString::to_string).collect()))
}

fn strings(lines: &[&str]) -> Vec<String> {
    lines.iter().map(ToString::to_string).collect()
}

#[test]
fn every_zone_done_lists_each_zone_in_order_and_has_nothing_to_do() {
    let zones = [
        (moved("cli", &[]), FollowedFolder::Brought(ZoneFolderOutcome::Moved { folder: folder("cli") })),
        (current("land"), FollowedFolder::Brought(ZoneFolderOutcome::AtTip { folder: folder("land") })),
        (moved("join", &[]), FollowedFolder::Brought(ZoneFolderOutcome::NoFolder)),
    ];
    assert_eq!(
        after_publish_report(&args("cli", &["land", "join"]), &zones, &[], &[]),
        Report {
            verb: "after-publish".to_string(),
            exit: ExitCode::Done,
            outcome: "after-published".to_string(),
            lines: strings(&[
                "zone cli moved from 4b825dc642cb6eb9a060e54bf8d69288fbee4904 to \
                 e69de29bb2d1d6434b8b29ae775ad8c2e48c5391",
                "brought the zone folder /work/zones/cli to e69de29bb2d1d6434b8b29ae775ad8c2e48c5391",
                "zone land already holds origin at 9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e; its branch did not move",
                "the zone folder /work/zones/land is already at 9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e",
                "zone join moved from 4b825dc642cb6eb9a060e54bf8d69288fbee4904 to \
                 e69de29bb2d1d6434b8b29ae775ad8c2e48c5391",
                "zone join has no zone folder",
            ]),
            owner: None,
            next: "nothing to do".to_string(),
            fields: vec![
                texts("moved", &["cli", "join"]),
                texts("current", &["land"]),
                texts("conflicted", &[]),
                texts("rebase", &[]),
                texts("folders_moved", &["/work/zones/cli"]),
                texts("folders_refused", &[]),
                texts("folders_failed", &[]),
                texts("on_merge", &[]),
                texts("held", &[]),
                ("paused".to_string(), OutValue::List(Vec::new())),
            ],
        }
    );
}

#[test]
fn requests_to_rebase_send_them_to_join() {
    let zones = [
        (moved("cli", &["r1", "r2"]), FollowedFolder::Brought(ZoneFolderOutcome::AtTip { folder: folder("cli") })),
        (moved("land", &["r3"]), FollowedFolder::Brought(ZoneFolderOutcome::NoFolder)),
    ];
    let report = after_publish_report(&args("cli", &["land"]), &zones, &[], &[]);
    assert_eq!(report.exit, ExitCode::Done);
    assert_eq!(report.outcome, "after-published");
    assert_eq!(report.owner, None);
    assert_eq!(report.next, "run ccwuji join in the folder of each request listed");
    assert_eq!(report.fields[3], texts("rebase", &["r1", "r2", "r3"]));
    assert_eq!(
        report.lines[1..3],
        strings(&["request r1 rebases at its next join", "request r2 rebases at its next join"])
    );
}

#[test]
fn a_conflicted_zone_paused_at_the_tip_is_done_with_its_coordinator_and_the_resolve_next() {
    let zones = [
        (moved("cli", &["r1"]), FollowedFolder::Brought(ZoneFolderOutcome::Moved { folder: folder("cli") })),
        (conflicted("land"), FollowedFolder::Brought(ZoneFolderOutcome::Moved { folder: folder("land") })),
    ];
    let pauses = [("land".to_string(), ZonePauseOutcome::Paused { folder: folder("land"), commit: oid(COMMIT) })];
    assert_eq!(
        after_publish_report(&args("cli", &["land"]), &zones, &[], &pauses),
        Report {
            verb: "after-publish".to_string(),
            exit: ExitCode::Done,
            outcome: "after-published".to_string(),
            lines: strings(&[
                "zone cli moved from 4b825dc642cb6eb9a060e54bf8d69288fbee4904 to \
                 e69de29bb2d1d6434b8b29ae775ad8c2e48c5391",
                "request r1 rebases at its next join",
                "brought the zone folder /work/zones/cli to e69de29bb2d1d6434b8b29ae775ad8c2e48c5391",
                "zone land left in place: its replay onto origin conflicted at \
                 3a7d1c9e5b2f8a4d6c0e9b1f7a3d5c8e2b4f6a90; paused in /work/zones/land",
                "Cargo.lock",
                "brought the zone folder /work/zones/land to 9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e",
            ]),
            owner: Some("the zone's coordinator".to_string()),
            next: "cd /work/zones/land, then ccwuji resolve --actor <name>".to_string(),
            fields: vec![
                texts("moved", &["cli"]),
                texts("current", &[]),
                texts("conflicted", &["land"]),
                texts("rebase", &["r1"]),
                texts("folders_moved", &["/work/zones/cli", "/work/zones/land"]),
                texts("folders_refused", &[]),
                texts("folders_failed", &[]),
                texts("on_merge", &[]),
                texts("held", &[]),
                (
                    "paused".to_string(),
                    OutValue::List(vec![OutValue::Object(vec![
                        ("zone".to_string(), OutValue::Text("land".to_string())),
                        ("folder".to_string(), OutValue::Text("/work/zones/land".to_string())),
                        ("commit".to_string(), OutValue::Text(COMMIT.to_string())),
                    ])]),
                ),
            ],
        }
    );
}

#[test]
fn several_conflicted_zones_without_a_folder_each_get_their_part() {
    let zones = [
        (conflicted("cli"), FollowedFolder::Brought(ZoneFolderOutcome::NoFolder)),
        (current("join"), FollowedFolder::Brought(ZoneFolderOutcome::NoFolder)),
        (conflicted("land"), FollowedFolder::Brought(ZoneFolderOutcome::NoFolder)),
    ];
    let pauses = [("cli".to_string(), ZonePauseOutcome::NoFolder), ("land".to_string(), ZonePauseOutcome::NoFolder)];
    let report = after_publish_report(&args("cli", &["join", "land"]), &zones, &[], &pauses);
    assert_eq!(report.exit, ExitCode::Done);
    assert_eq!(report.owner, None);
    assert_eq!(
        report.next,
        "ccwuji folder zone cli <path> --actor <name>, then ccwuji after-publish --move cli --actor <name>; \
         ccwuji folder zone land <path> --actor <name>, then ccwuji after-publish --move land --actor <name>"
    );
}

#[test]
fn a_folder_with_paths_in_the_way_is_refused_with_its_next_and_the_repeat() {
    let zones = [
        (current("cli"), refused("cli", in_the_way())),
        (moved("land", &[]), FollowedFolder::Brought(ZoneFolderOutcome::Moved { folder: folder("land") })),
    ];
    assert_eq!(
        after_publish_report(&args("cli", &["land"]), &zones, &[], &[]),
        Report {
            verb: "after-publish".to_string(),
            exit: ExitCode::Refused,
            outcome: "folder-not-moved".to_string(),
            lines: strings(&[
                "zone cli already holds origin at 9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e; its branch did not move",
                "the zone folder /work/zones/cli was not brought to 9c1f3e2a7b6d5c4e3f2a1b0c9d8e7f6a5b4c3d2e: local \
                 changes are in the way at:",
                "src/a.rs",
                "nothing in it changed",
                "zone land moved from 4b825dc642cb6eb9a060e54bf8d69288fbee4904 to \
                 e69de29bb2d1d6434b8b29ae775ad8c2e48c5391",
                "brought the zone folder /work/zones/land to e69de29bb2d1d6434b8b29ae775ad8c2e48c5391",
            ]),
            owner: Some("the zone folders listed".to_string()),
            next: format!(
                "{IN_THE_WAY}; then repeat the same command: ccwuji after-publish cli --move land --actor <name>"
            ),
            fields: vec![
                texts("moved", &["land"]),
                texts("current", &["cli"]),
                texts("conflicted", &[]),
                texts("rebase", &[]),
                texts("folders_moved", &["/work/zones/land"]),
                texts("folders_refused", &["/work/zones/cli"]),
                texts("folders_failed", &[]),
                texts("on_merge", &[]),
                texts("held", &[]),
                ("paused".to_string(), OutValue::List(Vec::new())),
            ],
        }
    );
}

#[test]
fn an_unmerged_folder_is_refused_with_its_next() {
    let unmerged = FolderRefusal::Unmerged(vec![PathBuf::from("Cargo.lock")]);
    let zones = [(moved("cli", &["r1"]), refused("cli", unmerged))];
    let report = after_publish_report(&args("cli", &[]), &zones, &[], &[]);
    assert_eq!(report.exit, ExitCode::Refused);
    assert_eq!(report.outcome, "folder-not-moved");
    assert_eq!(report.owner, Some("the zone folders listed".to_string()));
    assert_eq!(report.next, format!("{UNMERGED}; then repeat the same command: ccwuji after-publish cli --actor <name>"));
}

#[test]
fn a_folder_matching_no_zone_commit_is_refused_with_its_next() {
    let zones = [(current("cli"), refused("cli", FolderRefusal::NoZoneCommit))];
    let report = after_publish_report(&args("cli", &[]), &zones, &[], &[]);
    assert_eq!(report.exit, ExitCode::Refused);
    assert_eq!(report.outcome, "folder-not-moved");
    assert_eq!(report.owner, Some("the zone folders listed".to_string()));
    assert_eq!(
        report.next,
        format!("{NO_ZONE_COMMIT}; then repeat the same command: ccwuji after-publish cli --actor <name>")
    );
    assert_eq!(report.fields[5], texts("folders_refused", &["/work/zones/cli"]));
}

#[test]
fn a_failed_folder_is_a_failure_with_its_next() {
    let zones = [
        (moved("cli", &[]), failed("cli")),
        (current("land"), FollowedFolder::Brought(ZoneFolderOutcome::AtTip { folder: folder("land") })),
    ];
    let report = after_publish_report(&args("cli", &["land"]), &zones, &[], &[]);
    assert_eq!(report.exit, ExitCode::Failure);
    assert_eq!(report.outcome, "folder-failed");
    assert_eq!(report.owner, Some("the zone folders listed".to_string()));
    assert_eq!(
        report.next,
        format!("{FAILED}; then repeat the same command: ccwuji after-publish cli --move land --actor <name>")
    );
    assert_eq!(
        report.lines[1],
        "the zone folder /work/zones/cli was not brought to e69de29bb2d1d6434b8b29ae775ad8c2e48c5391: git could not \
         read its index"
    );
    assert_eq!(report.fields[4], texts("folders_moved", &[]));
    assert_eq!(report.fields[5], texts("folders_refused", &[]));
    assert_eq!(report.fields[6], texts("folders_failed", &["/work/zones/cli"]));
}

#[test]
fn a_failed_folder_beats_a_refused_one_in_either_order() {
    let refused_first = [(current("cli"), refused("cli", in_the_way())), (current("land"), failed("land"))];
    let failed_first = [(current("cli"), failed("cli")), (current("land"), refused("land", in_the_way()))];
    for zones in [refused_first, failed_first] {
        let report = after_publish_report(&args("cli", &["land"]), &zones, &[], &[]);
        assert_eq!(report.exit, ExitCode::Failure);
        assert_eq!(report.outcome, "folder-failed");
        assert_eq!(report.owner, Some("the zone folders listed".to_string()));
    }
}

#[test]
fn every_part_that_applies_is_in_the_fixed_order_whatever_the_zones_order() {
    let zones = [
        (conflicted("cli"), FollowedFolder::Brought(ZoneFolderOutcome::AtTip { folder: folder("cli") })),
        (moved("land", &["r1"]), failed("land")),
        (current("join"), refused("join", FolderRefusal::NoZoneCommit)),
        (moved("oplog", &[]), refused("oplog", FolderRefusal::Unmerged(vec![PathBuf::from("x.rs")]))),
        (current("gitio"), refused("gitio", in_the_way())),
    ];
    let pauses = [("cli".to_string(), ZonePauseOutcome::Paused { folder: folder("cli"), commit: oid(COMMIT) })];
    let report = after_publish_report(&args("cli", &["land", "join", "oplog", "gitio"]), &zones, &[], &pauses);
    assert_eq!(
        report.next,
        format!(
            "{IN_THE_WAY}; {UNMERGED}; {NO_ZONE_COMMIT}; {FAILED}; cd /work/zones/cli, then ccwuji resolve --actor <name>; then repeat the \
             same command: ccwuji after-publish cli --move land --move join --move oplog --move gitio --actor <name>"
        )
    );
    assert_eq!(report.exit, ExitCode::Failure);
    assert_eq!(
        report.fields[5],
        texts("folders_refused", &["/work/zones/join", "/work/zones/oplog", "/work/zones/gitio"])
    );
    assert_eq!(report.fields[6], texts("folders_failed", &["/work/zones/land"]));
}

#[test]
fn a_kind_shared_by_several_folders_is_one_part() {
    let zones = [(current("cli"), refused("cli", in_the_way())), (current("land"), refused("land", in_the_way()))];
    let report = after_publish_report(&args("cli", &["land"]), &zones, &[], &[]);
    assert_eq!(
        report.next,
        format!("{IN_THE_WAY}; then repeat the same command: ccwuji after-publish cli --move land --actor <name>")
    );
    assert_eq!(report.fields[5], texts("folders_refused", &["/work/zones/cli", "/work/zones/land"]));
}

#[test]
fn a_folder_on_a_partner_merge_is_left_with_its_line_and_changes_no_exit() {
    let left = |zone: &str| FollowedFolder::OnMerge(folder(zone));
    let left_line = "left /work/zones/land: on a partner merge for a run; ccwuji folder refresh brings it to the tip";
    let in_the_way_next =
        format!("{IN_THE_WAY}; then repeat the same command: ccwuji after-publish cli --move land --actor <name>");
    let rows = [
        ([(moved("cli", &[]), left("cli")), (current("land"), left("land"))], ExitCode::Done, "nothing to do"),
        (
            [(current("cli"), refused("cli", in_the_way())), (current("land"), left("land"))],
            ExitCode::Refused,
            in_the_way_next.as_str(),
        ),
    ];
    for (zones, exit, next) in rows {
        let report = after_publish_report(&args("cli", &["land"]), &zones, &[], &[]);
        assert_eq!((report.exit, report.next.as_str()), (exit, next), "{zones:?}");
        assert_eq!(report.lines.last().map(String::as_str), Some(left_line), "{zones:?}");
        assert_eq!(report.fields[4], texts("folders_moved", &[]), "{zones:?}");
        let on_merge: &[&str] = if exit == ExitCode::Done { &["/work/zones/cli", "/work/zones/land"] } else { &["/work/zones/land"] };
        assert_eq!(report.fields[7], texts("on_merge", on_merge), "{zones:?}");
    }
}

#[test]
fn a_held_zone_is_refused_with_its_line_its_holders_and_the_repeat() {
    let holder = LockRecord { start: None, pid: 4242, host: "build-7".to_string(), key: "join-op".to_string(), since: 1700000000 };
    let held = [("land".to_string(), holder)];
    let held_line = "zone land not moved: join-land is held by pid 4242 on build-7 since 1700000000 (unix seconds)";
    let at_tip = (moved("cli", &["r1"]), FollowedFolder::Brought(ZoneFolderOutcome::Moved { folder: folder("cli") }));
    let rows = [
        (
            vec![at_tip],
            ExitCode::Refused,
            "zone-held",
            Some("the holders of the join locks listed"),
            "repeat the same command: ccwuji after-publish cli --move land --actor <name>".to_string(),
        ),
        (
            vec![(current("cli"), refused("cli", in_the_way()))],
            ExitCode::Refused,
            "folder-not-moved",
            Some("the zone folders listed"),
            format!("{IN_THE_WAY}; then repeat the same command: ccwuji after-publish cli --move land --actor <name>"),
        ),
        (
            Vec::new(),
            ExitCode::Refused,
            "zone-held",
            Some("the holders of the join locks listed"),
            "repeat the same command: ccwuji after-publish cli --move land --actor <name>".to_string(),
        ),
    ];
    for (zones, exit, outcome, owner, next) in rows {
        let report = after_publish_report(&args("cli", &["land"]), &zones, &held, &[]);
        assert_eq!((report.exit, report.outcome.as_str()), (exit, outcome), "{zones:?}");
        assert_eq!(report.owner.as_deref(), owner, "{zones:?}");
        assert_eq!(report.next, next, "{zones:?}");
        assert_eq!(report.lines.last().map(String::as_str), Some(held_line), "{zones:?}");
        assert_eq!(report.fields[8], texts("held", &["land"]), "{zones:?}");
    }
}

#[test]
fn a_zone_found_paused_or_a_refused_pause_sets_line_exit_owner_and_next() {
    let found = ("land".to_string(), ZonePauseOutcome::Found { folder: folder("land"), commit: oid(COMMIT) });
    let refused = ("land".to_string(), ZonePauseOutcome::NotPaused { why: "read-only".to_string() });
    let at_tip = FollowedFolder::Brought(ZoneFolderOutcome::AtTip { folder: folder("cli") });
    let rows = [
        (
            "found: its line, Done, the coordinator, resolve",
            vec![(current("cli"), at_tip.clone())],
            found,
            ExitCode::Done,
            "after-published",
            "cd /work/zones/land, then ccwuji resolve --actor <name>",
            Some("zone land is paused in /work/zones/land: ccwuji resolve there first"),
        ),
        (
            "refused: pause-failed, the coordinator",
            vec![(conflicted("land"), FollowedFolder::Brought(ZoneFolderOutcome::AtTip { folder: folder("land") }))],
            refused.clone(),
            ExitCode::Failure,
            "pause-failed",
            "fix why zone land was not paused, then ccwuji after-publish --move land --actor <name>",
            Some("zone land not paused: read-only"),
        ),
        (
            "a failed folder beats a refused pause",
            vec![(conflicted("land"), FollowedFolder::Brought(ZoneFolderOutcome::AtTip { folder: folder("land") })), (current("cli"), failed("cli"))],
            refused,
            ExitCode::Failure,
            "folder-failed",
            "clear what stopped git in each zone folder that failed; fix why zone land was not paused, then ccwuji \
             after-publish --move land --actor <name>; then repeat the same command: ccwuji after-publish cli --move land --actor <name>",
            None,
        ),
    ];
    for (case, zones, pause, exit, outcome, next, line) in rows {
        let report = after_publish_report(&args("cli", &["land"]), &zones, &[], &[pause]);
        assert_eq!((report.exit, report.outcome.as_str(), report.next.as_str()), (exit, outcome, next), "{case}");
        let owner = if outcome == "folder-failed" { "the zone folders listed" } else { "the zone's coordinator" };
        assert_eq!(report.owner.as_deref(), Some(owner), "{case}");
        if let Some(line) = line {
            assert!(report.lines.contains(&line.to_string()), "{case}: {:?}", report.lines);
        }
    }
}
