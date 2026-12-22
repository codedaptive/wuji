// codechi:test rit

use super::{decide_back_out, BackOutStep, LandingMember, LandingState};
use gitio::Oid;
use oplog::ChangeId;

const ORIGIN: &str = "1111111111111111111111111111111111111111";
const LANDED: &str = "2222222222222222222222222222222222222222";
const OTHER: &str = "3333333333333333333333333333333333333333";

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn state() -> LandingState {
    LandingState {
        origin_at_start: oid(ORIGIN),
        earlier: Vec::new(),
        newest: LandingMember {
            change_id: ChangeId::parse("klmnopqrstuvwxyzklmnopqrstuvwxyz").unwrap(),
            zone: "land".to_string(),
            request: None,
            squash: oid("4444444444444444444444444444444444444444"),
            integration: oid(LANDED),
            resolution: None,
        },
        pending: None,
    }
}

#[test]
fn integration_at_origin_is_nothing() {
    assert_eq!(decide_back_out(&oid(ORIGIN), &oid(ORIGIN), None, false), BackOutStep::Nothing);
    assert_eq!(decide_back_out(&oid(ORIGIN), &oid(ORIGIN), Some(&state()), false), BackOutStep::Nothing);
}

#[test]
fn integration_off_origin_without_a_state_is_no_state() {
    assert_eq!(decide_back_out(&oid(ORIGIN), &oid(LANDED), None, false), BackOutStep::NoState);
}

#[test]
fn integration_at_the_states_commit_reverts_that_state() {
    assert_eq!(
        decide_back_out(&oid(ORIGIN), &oid(LANDED), Some(&state()), false),
        BackOutStep::Revert { landed: Box::new(state()), onto: oid(ORIGIN) }
    );
}

#[test]
fn back_out_follows_a_moved_origin_only_when_it_descends_from_the_start() {
    for (name, descends, expected) in [("advanced", true, OTHER), ("diverged", false, ORIGIN)] {
        assert_eq!(
            decide_back_out(&oid(OTHER), &oid(LANDED), Some(&state()), descends),
            BackOutStep::Revert { landed: Box::new(state()), onto: oid(expected) },
            "{name}"
        );
    }
}

const FIRST: &str = "5555555555555555555555555555555555555555";
const SECOND: &str = "6666666666666666666666666666666666666666";

fn member(change_id: &str, integration: &str) -> LandingMember {
    LandingMember {
        change_id: ChangeId::parse(change_id).unwrap(),
        zone: "land".to_string(),
        request: None,
        squash: oid("4444444444444444444444444444444444444444"),
        integration: oid(integration),
        resolution: None,
    }
}

fn batch(earlier: &[&str]) -> LandingState {
    LandingState {
        earlier: earlier.iter().map(|at| member("zyxwvutsrqponmlkzyxwvutsrqponmlk", at)).collect(),
        ..state()
    }
}

#[test]
fn batch_back_out_reverts_from_the_tip_or_the_point_before_the_newest() {
    let tip = || BackOutStep::Elsewhere { expected: oid("2222222222222222222222222222222222222222") };
    let revert = |earlier: &[&str]| BackOutStep::Revert { landed: Box::new(batch(earlier)), onto: oid(ORIGIN) };
    let rows = [
        ("batch of two at its tip", LANDED, batch(&[FIRST]), revert(&[FIRST])),
        ("batch of two before the newest", FIRST, batch(&[FIRST]), revert(&[FIRST])),
        ("batch of two elsewhere", OTHER, batch(&[FIRST]), tip()),
        (
            "batch of three before the newest",
            SECOND,
            batch(&[FIRST, SECOND]),
            revert(&[FIRST, SECOND]),
        ),
        ("batch of three at its first member", FIRST, batch(&[FIRST, SECOND]), tip()),
        ("batch of one at another commit", FIRST, batch(&[]), tip()),
    ];
    let failures: Vec<_> = rows
        .into_iter()
        .filter_map(|(name, integration, state, answer)| {
            let actual = decide_back_out(&oid(ORIGIN), &oid(integration), Some(&state), false);
            (actual != answer).then(|| format!("{name}: expected {answer:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
