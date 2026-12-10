//! publish_report: Published (pushed and not, each under push on and push off; one zone, two zones and none; no
//! resolution and two resolved members),
//! NothingToPublish, each with its exit, outcome, lines, owner, next and fields, pushed among them; OriginMoved as
//! origin_moved_report's answer for the same push and folder with pushed appended (origin_moved_report_tests pins its
//! text).

use std::path::Path;

use gitio::Oid;
use land::{LandRefs, PublishAnswer};

use super::{origin_moved_report, publish_report};
use crate::report::{fill_next_words, shell_word_for, ExitCode, OutValue, Report};

const ORIGIN: &str = "1111111111111111111111111111111111111111";
const FOUND: &str = "3333333333333333333333333333333333333333";
const RESOLVED_CORE: &str = "4444444444444444444444444444444444444444";
const RESOLVED_PEER: &str = "5555555555555555555555555555555555555555";

fn refs() -> LandRefs {
    LandRefs {
        origin_branch: "main".to_string(),
        integration_branch: "integration".to_string(),
        remote: "origin".to_string(),
    }
}

fn text(name: &str, value: &str) -> (String, OutValue) {
    (name.to_string(), OutValue::Text(value.to_string()))
}

fn pushed(value: bool) -> (String, OutValue) {
    ("pushed".to_string(), OutValue::Bool(value))
}

fn zones(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

fn no_resolutions() -> (String, OutValue) {
    ("resolutions".to_string(), OutValue::List(Vec::new()))
}

fn moved() -> PublishAnswer {
    PublishAnswer::OriginMoved { found: Oid::parse(FOUND).unwrap() }
}

#[test]
fn published_names_the_landed_commit_and_where_it_is() {
    let rows = [
        (true, true, "published 1111111111111111111111111111111111111111: origin's main and the local main are at it"),
        (true, false, "published 1111111111111111111111111111111111111111: origin's main and the local main are at it"),
        (
            false,
            false,
            "published 1111111111111111111111111111111111111111: the local main is at it; this publish pushed nothing \
             to origin",
        ),
        (
            false,
            true,
            "published 1111111111111111111111111111111111111111: the local main is at it; this publish pushed nothing \
             to origin",
        ),
    ];
    for (was_pushed, push, first) in rows {
        assert_eq!(
            publish_report(
                &PublishAnswer::Published { origin: Oid::parse(ORIGIN).unwrap() },
                was_pushed,
                push,
                &refs(),
                &zones(&["core"]),
                &[],
                None
            ),
            Report {
                verb: "publish".to_string(),
                exit: ExitCode::Done,
                outcome: "published".to_string(),
                lines: vec![first.to_string(), "the landing state and the zone's squash ref are removed".to_string()],
                owner: None,
                next: "ccwuji after-publish core --actor <name>".to_string(),
                fields: vec![text("origin", ORIGIN), no_resolutions(), pushed(was_pushed)],
            },
            "pushed {was_pushed}, push {push}"
        );
    }
}

#[test]
fn published_of_two_zones_or_none_names_after_publish_for_each_zone() {
    let rows = [
        (
            zones(&["core", "peer"]),
            "the landing state and the squash refs of zones core, peer are removed",
            "ccwuji after-publish core --actor <name>, then ccwuji after-publish peer --actor <name>",
        ),
        (
            zones(&[]),
            "the landing state and the zone's squash ref are removed",
            "ccwuji after-publish <zone> --actor <name> for each zone this landing published",
        ),
        (
            zones(&["my zone", "peer"]),
            "the landing state and the squash refs of zones my zone, peer are removed",
            "ccwuji after-publish 'my zone' --actor <name>, then ccwuji after-publish peer --actor <name>",
        ),
    ];
    for (batch, second, next) in rows {
        let origin = Oid::parse(ORIGIN).unwrap();
        let mut report = publish_report(&PublishAnswer::Published { origin }, true, true, &refs(), &batch, &[], None);
        report.next = fill_next_words(&report.next, |word| shell_word_for(word, false));
        assert_eq!(
            report,
            Report {
                verb: "publish".to_string(),
                exit: ExitCode::Done,
                outcome: "published".to_string(),
                lines: vec![
                    "published 1111111111111111111111111111111111111111: origin's main and the local main are at it"
                        .to_string(),
                    second.to_string(),
                ],
                owner: None,
                next: next.to_string(),
                fields: vec![text("origin", ORIGIN), no_resolutions(), pushed(true)],
            },
            "zones {batch:?}"
        );
    }
}

#[test]
fn origin_moved_is_origin_moved_report_with_pushed_appended() {
    let rows = [(true, Some(Path::new("/work/integration")), false), (false, None, true)];
    for (push, folder, was_pushed) in rows {
        let mut expected = origin_moved_report(&Oid::parse(FOUND).unwrap(), push, &refs(), folder);
        expected.fields.push(pushed(was_pushed));
        assert_eq!(
            publish_report(&moved(), was_pushed, push, &refs(), &[], &[], folder),
            expected,
            "push {push}, folder {folder:?}, pushed {was_pushed}"
        );
    }
}

#[test]
fn nothing_to_publish_is_done_with_pushed_false() {
    for push in [true, false] {
        assert_eq!(
            publish_report(&PublishAnswer::NothingToPublish, false, push, &refs(), &[], &[], None),
            Report {
                verb: "publish".to_string(),
                exit: ExitCode::Done,
                outcome: "nothing-to-publish".to_string(),
                lines: vec!["no landing is waiting to be published".to_string()],
                owner: None,
                next: "nothing to do".to_string(),
                fields: vec![pushed(false)],
            },
            "push {push}"
        );
    }
}

#[test]
fn published_names_each_resolved_member_in_landing_order() {
    let resolutions = vec![
        ("zqxnmwkrtpvsloyuytlmnwqxrkopzsvu".to_string(), Oid::parse(RESOLVED_CORE).unwrap()),
        ("kpvsmwqxrtzylonuytlmnwqxrkopzsva".to_string(), Oid::parse(RESOLVED_PEER).unwrap()),
    ];
    let report = publish_report(
        &PublishAnswer::Published { origin: Oid::parse(ORIGIN).unwrap() },
        true,
        true,
        &refs(),
        &zones(&["core", "peer"]),
        &resolutions,
        None,
    );
    assert_eq!(
        report.lines,
        vec![
            "published 1111111111111111111111111111111111111111: origin's main and the local main are at it"
                .to_string(),
            "the landing state and the squash refs of zones core, peer are removed".to_string(),
            "zqxnmwkrtpvsloyuytlmnwqxrkopzsvu was landed on the resolution 4444444444444444444444444444444444444444"
                .to_string(),
            "kpvsmwqxrtzylonuytlmnwqxrkopzsva was landed on the resolution 5555555555555555555555555555555555555555"
                .to_string(),
        ]
    );
    assert_eq!(
        report.fields,
        vec![
            text("origin", ORIGIN),
            (
                "resolutions".to_string(),
                OutValue::List(vec![
                    OutValue::Object(vec![
                        text("change_id", "zqxnmwkrtpvsloyuytlmnwqxrkopzsvu"),
                        text("commit", RESOLVED_CORE),
                    ]),
                    OutValue::Object(vec![
                        text("change_id", "kpvsmwqxrtzylonuytlmnwqxrkopzsva"),
                        text("commit", RESOLVED_PEER),
                    ]),
                ]),
            ),
            pushed(true),
        ]
    );
}
