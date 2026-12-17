// codechi:test rit
//! decode_landing_state: the batch form (a batch of one, a batch of two, with pending, a zone needing escapes), the
//! one-landing form read as a batch of one (with and without pending), members on a resolution (two paths in the
//! one-landing form, none in the batch form; the same texts encode_landing_state_tests writes, so the two make a round
//! trip), and the batch form refused for an empty landings array, a missing key and a resolution without resolved,
//! each from text written out by hand.

use super::{decode_landing_state, encode_landing_state, LandingMember, LandingState, Resolution};
use gitio::Oid;
use oplog::ChangeId;
use std::path::PathBuf;

/// The one helper building values only a constructor makes (Oid::parse).
fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

fn member(change_id: &str, zone: &str, squash: &str, integration: &str) -> LandingMember {
    LandingMember {
        change_id: ChangeId::parse(change_id).unwrap(),
        zone: zone.to_string(),
        request: None,
        squash: oid(squash),
        integration: oid(integration),
        resolution: None,
    }
}

/// `given` landed on a resolution: commit 7777... and `paths`, in order.
fn resolved(given: LandingMember, paths: &[&str]) -> LandingMember {
    let paths = paths.iter().map(PathBuf::from).collect();
    let commit = oid("7777777777777777777777777777777777777777");
    LandingMember { resolution: Some(Resolution { commit, paths }), ..given }
}

fn requested(given: LandingMember, request: &str) -> LandingMember {
    LandingMember { request: Some(request.to_string()), ..given }
}

fn gitio() -> LandingMember {
    member(
        "zyxwvutsrqponmlkzyxwvutsrqponmlk",
        "gitio",
        "4444444444444444444444444444444444444444",
        "5555555555555555555555555555555555555555",
    )
}

fn zone(name: &str) -> LandingMember {
    member(
        "klmnopqrstuvwxyzklmnopqrstuvwxyz",
        name,
        "2222222222222222222222222222222222222222",
        "3333333333333333333333333333333333333333",
    )
}

fn state(earlier: Vec<LandingMember>, newest: LandingMember, pending: Option<&str>) -> Result<LandingState, String> {
    Ok(LandingState {
        origin_at_start: oid("1111111111111111111111111111111111111111"),
        earlier,
        newest,
        pending: pending.map(oid),
    })
}

#[test]
fn decode_landing_state_reads_both_forms_and_refuses_a_batch_without_a_member_or_a_key() {
    let rows = [
        (
            "batch of one",
            "{\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"landings\":[{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"2222222222222222222222222222222222222222\",\"integration\":\"3333333333333333333333333333333333333333\"}]}\n",
            state(vec![], zone("land"), None),
        ),
        (
            "batch of two, the last member the newest",
            "{\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"landings\":[{\"change_id\":\"zyxwvutsrqponmlkzyxwvutsrqponmlk\",\"zone\":\"gitio\",\"squash\":\"4444444444444444444444444444444444444444\",\"integration\":\"5555555555555555555555555555555555555555\"},{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"2222222222222222222222222222222222222222\",\"integration\":\"3333333333333333333333333333333333333333\"}]}\n",
            state(vec![gitio()], zone("land"), None),
        ),
        (
            "with pending",
            "{\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"landings\":[{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"2222222222222222222222222222222222222222\",\"integration\":\"3333333333333333333333333333333333333333\"}],\"pending\":\"6666666666666666666666666666666666666666\"}\n",
            state(vec![], zone("land"), Some("6666666666666666666666666666666666666666")),
        ),
        (
            "a zone needing escapes",
            "{\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"landings\":[{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"a\\\"b\\\\c\",\"squash\":\"2222222222222222222222222222222222222222\",\"integration\":\"3333333333333333333333333333333333333333\"}]}\n",
            state(vec![], zone("a\"b\\c"), None),
        ),
        (
            "the one-landing form is a batch of one",
            "{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"2222222222222222222222222222222222222222\",\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"integration\":\"3333333333333333333333333333333333333333\"}\n",
            state(vec![], zone("land"), None),
        ),
        (
            "the one-landing form with pending",
            "{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"2222222222222222222222222222222222222222\",\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"integration\":\"3333333333333333333333333333333333333333\",\"pending\":\"6666666666666666666666666666666666666666\"}\n",
            state(vec![], zone("land"), Some("6666666666666666666666666666666666666666")),
        ),
        (
            "an empty landings array is refused",
            "{\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"landings\":[]}\n",
            Err("expected a landing in the landings array at byte 74: it is empty".to_string()),
        ),
        (
            "a member missing its zone is refused",
            "{\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"landings\":[{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"squash\":\"2222222222222222222222222222222222222222\",\"integration\":\"3333333333333333333333333333333333333333\"}]}\n",
            Err("expected ,\"zone\": at byte 121".to_string()),
        ),
        (
            "the one-landing form on a resolution of two paths, before pending",
            "{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"2222222222222222222222222222222222222222\",\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"integration\":\"3333333333333333333333333333333333333333\",\"resolution\":\"7777777777777777777777777777777777777777\",\"resolved\":[\"src/a.rs\",\"src/b.rs\"],\"pending\":\"6666666666666666666666666666666666666666\"}\n",
            state(
                vec![],
                resolved(zone("land"), &["src/a.rs", "src/b.rs"]),
                Some("6666666666666666666666666666666666666666"),
            ),
        ),
        (
            "the earlier member on a resolution of no paths, the newest plain",
            "{\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"landings\":[{\"change_id\":\"zyxwvutsrqponmlkzyxwvutsrqponmlk\",\"zone\":\"gitio\",\"squash\":\"4444444444444444444444444444444444444444\",\"integration\":\"5555555555555555555555555555555555555555\",\"resolution\":\"7777777777777777777777777777777777777777\",\"resolved\":[]},{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"2222222222222222222222222222222222222222\",\"integration\":\"3333333333333333333333333333333333333333\"}]}\n",
            state(vec![resolved(gitio(), &[])], zone("land"), None),
        ),
        (
            "a resolution without resolved is refused",
            "{\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"landings\":[{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"2222222222222222222222222222222222222222\",\"integration\":\"3333333333333333333333333333333333333333\",\"resolution\":\"7777777777777777777777777777777777777777\"}]}\n",
            Err("expected ,\"resolved\": at byte 300".to_string()),
        ),
        (
            "the one-landing form of a request squash",
            "{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"request\":\"docs-fix\",\"squash\":\"2222222222222222222222222222222222222222\",\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"integration\":\"3333333333333333333333333333333333333333\"}\n",
            state(vec![], requested(zone("land"), "docs-fix"), None),
        ),
        (
            "the batch form, the newest member a request squash",
            "{\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"landings\":[{\"change_id\":\"zyxwvutsrqponmlkzyxwvutsrqponmlk\",\"zone\":\"gitio\",\"squash\":\"4444444444444444444444444444444444444444\",\"integration\":\"5555555555555555555555555555555555555555\"},{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"request\":\"docs-fix\",\"squash\":\"2222222222222222222222222222222222222222\",\"integration\":\"3333333333333333333333333333333333333333\"}]}\n",
            state(vec![gitio()], requested(zone("land"), "docs-fix"), None),
        ),
    ];
    for (name, text, expected) in rows {
        assert_eq!(decode_landing_state(text), expected, "{name}");
    }
}

#[test]
fn decode_landing_state_reads_back_what_encode_landing_state_writes() {
    let request = |given| requested(given, "a\"b/docs");
    let resolution = |given| resolved(given, &["src/a.rs"]);
    let pending = Some("6666666666666666666666666666666666666666");
    let rows = [
        ("one landing, plain", vec![], zone("land"), None),
        ("one landing, a request", vec![], request(zone("land")), None),
        ("one landing, a request on a resolution, pending", vec![], resolution(request(zone("land"))), pending),
        ("batch, the earlier a request", vec![request(gitio())], zone("land"), None),
        ("batch, both requests", vec![request(gitio())], request(zone("land")), pending),
        ("batch, a request on a resolution", vec![gitio()], resolution(request(zone("land"))), None),
    ];
    for (name, earlier, newest, pending) in rows {
        let given = state(earlier, newest, pending).unwrap();
        assert_eq!(decode_landing_state(&encode_landing_state(&given)), Ok(given), "{name}");
    }
}
