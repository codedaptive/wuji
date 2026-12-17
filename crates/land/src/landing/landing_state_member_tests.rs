// codechi:test rit
//! LandingState::member: a state naming another commit, this commit as the newest member and as an
//! earlier one (that member's change ID), with literal ids.

use crate::landing::{LandingMember, LandingState};
use gitio::Oid;
use oplog::ChangeId;

const COMMIT: &str = "1111111111111111111111111111111111111111";
const ORIGIN: &str = "2222222222222222222222222222222222222222";
const OTHER: &str = "3333333333333333333333333333333333333333";

/// The one helper building values only a constructor makes (Oid::parse).
fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn member(change: &str, squash: &str) -> LandingMember {
    LandingMember {
        change_id: ChangeId::parse(change).unwrap(),
        zone: "land".to_string(),
        request: None,
        squash: oid(squash),
        integration: oid(squash),
        resolution: None,
    }
}

/// A batch: an earlier member with squash `earlier` and change zyxw..., the newest with squash `newest` and change
/// klmn....
fn batch(earlier: &str, newest: &str) -> LandingState {
    LandingState {
        origin_at_start: oid(ORIGIN),
        earlier: vec![member("zyxwvutsrqponmlkzyxwvutsrqponmlk", earlier)],
        newest: member("klmnopqrstuvwxyzklmnopqrstuvwxyz", newest),
        pending: None,
    }
}

#[test]
fn member_finds_the_member_whose_squash_is_the_commit() {
    let change = |id: &str| Some(ChangeId::parse(id).unwrap());
    let rows = [
        ("state names other commits", Some(batch(OTHER, ORIGIN)), None),
        ("newest member", Some(batch(OTHER, COMMIT)), change("klmnopqrstuvwxyzklmnopqrstuvwxyz")),
        ("earlier member", Some(batch(COMMIT, OTHER)), change("zyxwvutsrqponmlkzyxwvutsrqponmlk")),
    ];
    for (name, state, expected) in rows {
        let found = state.as_ref().and_then(|s| s.member(&oid(COMMIT))).map(|member| member.change_id.clone());
        assert_eq!(found, expected, "{name}");
    }
}
