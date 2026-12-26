// codechi:test rit
//! join_report: each join answer as its exact report, after the save's lines and fields.
//! Unit tests: join/save_part is pure and used directly.

use std::path::PathBuf;

use wuji_types::{AsZone, BaseJoinAnswer, JoinAnswer, Oid, RequestBase, SaveOutcome};

use super::{join_report, JoinOutcome};
use verbs::report::{ExitCode, OutValue, Report};
use verbs::zone_folder_move::{FolderRefusal, FollowedFolder, ZoneFolderOutcome};

const REQUEST: &str = "refs/heads/req/core/fix-1";
const ZONE: &str = "refs/heads/zone/core";
const HEAD: &str = "4444444444444444444444444444444444444444";
const TREE: &str = "5555555555555555555555555555555555555555";
const FROM: &str = "1111111111111111111111111111111111111111";
const TO: &str = "2222222222222222222222222222222222222222";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn outcome(answer: JoinAnswer) -> JoinOutcome {
    JoinOutcome {
        request_ref: REQUEST.to_string(),
        snapshot_written: false,
        finished_move: None,
        save: SaveOutcome {
            commit: oid(HEAD),
            tree: oid(TREE),
            written: false,
            change_id: None,
            refused: Vec::new(),
            saved: vec![],
        },
        answer: BaseJoinAnswer::Plain(answer),
        as_zone: Vec::new(),
        zone: "core".to_string(),
        zone_folder: None,
    }
}

fn text(name: &str, value: &str) -> (String, OutValue) {
    (name.to_string(), OutValue::Text(value.to_string()))
}

/// request_ref, then save_part's fields for the unwritten save above, then `answer`'s.
fn fields(answer: Vec<(String, OutValue)>) -> Vec<(String, OutValue)> {
    let mut all = vec![
        text("request_ref", REQUEST),
        ("finished_move_from".to_string(), OutValue::Null),
        ("finished_move_to".to_string(), OutValue::Null),
        text("saved_commit", HEAD),
        ("saved_written".to_string(), OutValue::Bool(false)),
        ("change_id".to_string(), OutValue::Null),
        ("refused".to_string(), OutValue::Texts(Vec::new())),
        ("saved".to_string(), OutValue::Raw(Vec::new())),
    ];
    all.extend(answer);
    all
}

#[test]
fn joined_has_nothing_left_to_do() {
    let answer = JoinAnswer::Joined { zone_ref: ZONE.to_string(), request_tip: oid(TO) };
    assert_eq!(
        join_report(&outcome(answer)),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Done,
            outcome: "joined".to_string(),
            lines: vec![
                "no unsaved work".to_string(),
                "joined: the request tip 2222222222222222222222222222222222222222 is already in \
                 refs/heads/zone/core; nothing moved"
                    .to_string(),
            ],
            owner: None,
            next: "nothing to do: the request is on the zone".to_string(),
            fields: fields(vec![text("zone_ref", ZONE), text("request_tip", TO)]),
        }
    );
}

#[test]
fn fast_forwarded_is_joined() {
    let answer = JoinAnswer::FastForwarded { zone_ref: ZONE.to_string(), from: oid(FROM), to: oid(TO) };
    assert_eq!(
        join_report(&outcome(answer)),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Done,
            outcome: "joined".to_string(),
            lines: vec![
                "no unsaved work".to_string(),
                "joined: refs/heads/zone/core moved forward from 1111111111111111111111111111111111111111 to \
                 2222222222222222222222222222222222222222"
                    .to_string(),
            ],
            owner: None,
            next: "nothing to do: the request is on the zone".to_string(),
            fields: fields(vec![text("zone_ref", ZONE), text("from", FROM), text("to", TO)]),
        }
    );
}

#[test]
fn rebased_is_done_and_joins_again() {
    let answer = JoinAnswer::Rebased {
        request_ref: REQUEST.to_string(),
        from: oid(FROM),
        to: oid(TO),
        folder_tree: None,
        not_replayed: vec![],
    };
    assert_eq!(
        join_report(&outcome(answer)),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Done,
            outcome: "rebased".to_string(),
            lines: vec![
                "no unsaved work".to_string(),
                "rebased: refs/heads/req/core/fix-1 moved from 1111111111111111111111111111111111111111 to \
                 2222222222222222222222222222222222222222, replayed onto the zone; the folder moved with it"
                    .to_string(),
            ],
            owner: None,
            next: "ccwuji join".to_string(),
            fields: fields(vec![text("from", FROM), text("to", TO)]),
        }
    );
}

#[test]
fn conflicted_is_exit_1_listing_the_files() {
    let answer = JoinAnswer::Conflicted {
        commit: oid(FROM),
        files: vec![PathBuf::from("src/a.rs"), PathBuf::from("docs/b.md")],
        state: PathBuf::from("/r/.git/worktrees/fix-1/wuji-join.json"),
        not_replayed: vec![],
    };
    assert_eq!(
        join_report(&outcome(answer)),
        Report {
            verb: "join".to_string(),
            exit: ExitCode::Conflict,
            outcome: "conflicted".to_string(),
            lines: vec![
                "no unsaved work".to_string(),
                "conflicted: commit 1111111111111111111111111111111111111111 did not apply; no ref moved and the \
                 folder stays at the request tip"
                    .to_string(),
                "  src/a.rs".to_string(),
                "  docs/b.md".to_string(),
                "ccwuji resolve writes both sides into these files with markers; fix them, then run ccwuji resolve again"
                    .to_string(),
            ],
            owner: None,
            next: "ccwuji resolve".to_string(),
            fields: fields(vec![
                text("commit", FROM),
                ("files".to_string(), OutValue::Texts(vec!["src/a.rs".to_string(), "docs/b.md".to_string()])),
                text("state", "/r/.git/worktrees/fix-1/wuji-join.json"),
            ]),
        }
    );
}

#[test]
fn conflicted_names_both_refs_moved_by_save_first() {
    let answer = JoinAnswer::Conflicted {
        commit: oid(FROM), files: vec![PathBuf::from("src/a.rs")],
        state: PathBuf::from("/r/.git/worktrees/fix-1/wuji-join.json"),
        not_replayed: vec![],
    };
    let mut result = outcome(answer);
    result.save.written = true;
    result.snapshot_written = true;
    assert_eq!(join_report(&result), Report {
        verb: "join".to_string(), exit: ExitCode::Conflict, outcome: "conflicted".to_string(),
        lines: vec![
            "work saved at join as 4444444444444444444444444444444444444444".to_string(),
            "conflicted: commit 1111111111111111111111111111111111111111 did not apply; refs/heads/req/core/fix-1 and the snapshot ref moved as the work was saved first; no other ref moved and the folder stays at the request tip".to_string(),
            "  src/a.rs".to_string(),
            "ccwuji resolve writes both sides into these files with markers; fix them, then run ccwuji resolve again".to_string(),
        ],
        owner: None, next: "ccwuji resolve".to_string(),
        fields: vec![
            ("request_ref".to_string(), OutValue::Text("refs/heads/req/core/fix-1".to_string())),
            ("finished_move_from".to_string(), OutValue::Null), ("finished_move_to".to_string(), OutValue::Null),
            ("saved_commit".to_string(), OutValue::Text("4444444444444444444444444444444444444444".to_string())),
            ("saved_written".to_string(), OutValue::Bool(true)), ("change_id".to_string(), OutValue::Null),
            ("refused".to_string(), OutValue::Texts(vec![])),
            ("saved".to_string(), OutValue::Raw(vec![])),
            ("commit".to_string(), OutValue::Text("1111111111111111111111111111111111111111".to_string())),
            ("files".to_string(), OutValue::Texts(vec!["src/a.rs".to_string()])),
            ("state".to_string(), OutValue::Text("/r/.git/worktrees/fix-1/wuji-join.json".to_string())),
        ],
    });
}

#[test]
fn joined_names_a_snapshot_only_move() {
    let answer = JoinAnswer::Joined { zone_ref: ZONE.to_string(), request_tip: oid(TO) };
    let mut result = outcome(answer);
    result.snapshot_written = true;
    assert_eq!(join_report(&result), Report {
        verb: "join".to_string(), exit: ExitCode::Done, outcome: "joined".to_string(),
        lines: vec![
            "no unsaved work".to_string(),
            "joined: the request tip 2222222222222222222222222222222222222222 is already in refs/heads/zone/core; the snapshot ref moved as the work was saved first; nothing else moved".to_string(),
        ],
        owner: None, next: "nothing to do: the request is on the zone".to_string(),
        fields: vec![
            ("request_ref".to_string(), OutValue::Text("refs/heads/req/core/fix-1".to_string())),
            ("finished_move_from".to_string(), OutValue::Null), ("finished_move_to".to_string(), OutValue::Null),
            ("saved_commit".to_string(), OutValue::Text("4444444444444444444444444444444444444444".to_string())),
            ("saved_written".to_string(), OutValue::Bool(false)), ("change_id".to_string(), OutValue::Null),
            ("refused".to_string(), OutValue::Texts(vec![])),
            ("saved".to_string(), OutValue::Raw(vec![])),
            ("zone_ref".to_string(), OutValue::Text("refs/heads/zone/core".to_string())),
            ("request_tip".to_string(), OutValue::Text("2222222222222222222222222222222222222222".to_string())),
        ],
    });
}

#[test]
fn as_zone_partners_are_named_before_the_answer() {
    let mut result = outcome(JoinAnswer::Joined { zone_ref: ZONE.to_string(), request_tip: oid(TO) });
    result.as_zone = vec![
        AsZone { zone: "web".to_string(), request: "r2".to_string(), why: "joined or gone".to_string() },
        AsZone { zone: "api".to_string(), request: "r3".to_string(), why: "holds this request's own work".to_string() },
    ];
    let entry = |zone: &str, request: &str, why: &str| {
        OutValue::Object(vec![text("zone", zone), text("request", request), text("why", why)])
    };
    assert_eq!(join_report(&result), Report {
        verb: "join".to_string(), exit: ExitCode::Done, outcome: "joined".to_string(),
        lines: vec![
            "no unsaved work".to_string(),
            "partner web/r2 read as zone web's tip: joined or gone".to_string(),
            "partner api/r3 read as zone api's tip: holds this request's own work".to_string(),
            "joined: the request tip 2222222222222222222222222222222222222222 is already in refs/heads/zone/core; nothing moved".to_string(),
        ],
        owner: None, next: "nothing to do: the request is on the zone".to_string(),
        fields: fields(vec![
            text("zone_ref", ZONE),
            text("request_tip", TO),
            ("as_zone".to_string(), OutValue::List(vec![
                entry("web", "r2", "joined or gone"),
                entry("api", "r3", "holds this request's own work"),
            ])),
        ]),
    });
}

/// A row's name, the followed zone folder, then the report's expected lines, owner and next.
type FolderRow =
    (&'static str, Result<FollowedFolder, String>, Vec<&'static str>, Option<&'static str>, &'static str);

#[test]
fn a_fast_forward_notes_the_zone_folder_it_followed() {
    let fast_forward = || JoinAnswer::FastForwarded { zone_ref: ZONE.to_string(), from: oid(FROM), to: oid(TO) };
    let joined_line = "joined: refs/heads/zone/core moved forward from 1111111111111111111111111111111111111111 to \
                       2222222222222222222222222222222222222222";
    let folder = PathBuf::from("/work/zones/core");
    let in_the_way = vec![PathBuf::from("Cargo.toml"), PathBuf::from("src/core/c.txt")];
    let rows: Vec<FolderRow> = vec![
        (
            "refused in the way",
            Ok(FollowedFolder::Brought(ZoneFolderOutcome::Refused {
                folder: folder.clone(),
                why: FolderRefusal::InTheWay(in_the_way),
            })),
            vec![
                "no unsaved work",
                joined_line,
                "zone folder /work/zones/core not moved: local changes are in the way at Cargo.toml, src/core/c.txt",
            ],
            Some("the zone's coordinator"),
            "move each path listed as in the way out of its zone folder, or put it back to that folder's index copy, \
             and leave the index as it is; then ccwuji folder refresh /work/zones/core --actor <name>",
        ),
        (
            "moved",
            Ok(FollowedFolder::Brought(ZoneFolderOutcome::Moved { folder: folder.clone() })),
            vec!["no unsaved work", joined_line],
            None,
            "nothing to do: the request is on the zone",
        ),
        (
            "left on a partner merge",
            Ok(FollowedFolder::OnMerge(folder.clone())),
            vec![
                "no unsaved work",
                joined_line,
                "left /work/zones/core: on a partner merge for a run; ccwuji folder refresh brings it to the tip",
            ],
            None,
            "nothing to do: the request is on the zone",
        ),
        (
            "worktrees not listed",
            Err("git could not list the repository's worktrees".to_string()),
            vec![
                "no unsaved work",
                joined_line,
                "zone folder of zone core not moved: git could not list the repository's worktrees",
            ],
            Some("the zone's coordinator"),
            "once git answers again, run ccwuji folder refresh --actor <name> in zone core's folder",
        ),
    ];
    for (name, zone_folder, lines, owner, next) in rows {
        let mut result = outcome(fast_forward());
        result.zone_folder = Some(zone_folder);
        assert_eq!(
            join_report(&result),
            Report {
                verb: "join".to_string(),
                exit: ExitCode::Done,
                outcome: "joined".to_string(),
                lines: lines.iter().map(|line| line.to_string()).collect(),
                owner: owner.map(str::to_string),
                next: next.to_string(),
                fields: fields(vec![text("zone_ref", ZONE), text("from", FROM), text("to", TO)]),
            },
            "row {name}"
        );
    }
}

#[test]
fn refusal_answers_are_failures() {
    let files_written =
        JoinAnswer::FilesWritten { commit: oid(FROM), files: Vec::new(), skipped: Vec::new(), gitlinks: Vec::new() };
    let mut nothing_to_join = outcome(JoinAnswer::Joined { zone_ref: ZONE.to_string(), request_tip: oid(TO) });
    nothing_to_join.answer =
        BaseJoinAnswer::NothingToJoin { base: RequestBase { base: oid(FROM), partners: Vec::new() } };
    let rows = [
        ("files-written", outcome(files_written), "join answered files-written, which only resolve gives"),
        ("nothing-to-join", nothing_to_join, "join answered nothing-to-join, which is a refusal"),
    ];
    for (name, result, line) in rows {
        assert_eq!(
            join_report(&result),
            Report {
                verb: "join".to_string(),
                exit: ExitCode::Failure,
                outcome: "failed".to_string(),
                lines: vec![line.to_string()],
                owner: None,
                next: "repeat the same command".to_string(),
                fields: Vec::new(),
            },
            "row {name}"
        );
    }
}
