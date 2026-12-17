// codechi:test rit
//! encode_landing_state: the one-landing form for a batch of one (with and without pending, and with a zone needing
//! escapes, and on a resolution of two paths before pending) and the batch form for a batch of two (plain, and with
//! the earlier member on a resolution of no paths), each against text written out by hand.

use super::{encode_landing_state, LandingMember, LandingState, Resolution};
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

fn state(earlier: Vec<LandingMember>, newest: LandingMember, pending: Option<&str>) -> LandingState {
    LandingState {
        origin_at_start: oid("1111111111111111111111111111111111111111"),
        earlier,
        newest,
        pending: pending.map(oid),
    }
}

#[test]
fn encode_landing_state_writes_one_landing_alone_and_the_batch_form_from_two() {
    let rows = [
        (
            "batch of one",
            state(vec![], zone("land"), None),
            "{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"2222222222222222222222222222222222222222\",\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"integration\":\"3333333333333333333333333333333333333333\"}\n",
        ),
        (
            "batch of two",
            state(vec![gitio()], zone("land"), None),
            "{\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"landings\":[{\"change_id\":\"zyxwvutsrqponmlkzyxwvutsrqponmlk\",\"zone\":\"gitio\",\"squash\":\"4444444444444444444444444444444444444444\",\"integration\":\"5555555555555555555555555555555555555555\"},{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"2222222222222222222222222222222222222222\",\"integration\":\"3333333333333333333333333333333333333333\"}]}\n",
        ),
        (
            "with pending",
            state(vec![], zone("land"), Some("6666666666666666666666666666666666666666")),
            "{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"2222222222222222222222222222222222222222\",\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"integration\":\"3333333333333333333333333333333333333333\",\"pending\":\"6666666666666666666666666666666666666666\"}\n",
        ),
        (
            "a zone needing escapes",
            state(vec![], zone("a\"b\\c"), None),
            "{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"a\\\"b\\\\c\",\"squash\":\"2222222222222222222222222222222222222222\",\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"integration\":\"3333333333333333333333333333333333333333\"}\n",
        ),
        (
            "one landing on a resolution of two paths, before pending",
            state(
                vec![],
                resolved(zone("land"), &["src/a.rs", "src/b.rs"]),
                Some("6666666666666666666666666666666666666666"),
            ),
            "{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"2222222222222222222222222222222222222222\",\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"integration\":\"3333333333333333333333333333333333333333\",\"resolution\":\"7777777777777777777777777777777777777777\",\"resolved\":[\"src/a.rs\",\"src/b.rs\"],\"pending\":\"6666666666666666666666666666666666666666\"}\n",
        ),
        (
            "the earlier member on a resolution of no paths, the newest plain",
            state(vec![resolved(gitio(), &[])], zone("land"), None),
            "{\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"landings\":[{\"change_id\":\"zyxwvutsrqponmlkzyxwvutsrqponmlk\",\"zone\":\"gitio\",\"squash\":\"4444444444444444444444444444444444444444\",\"integration\":\"5555555555555555555555555555555555555555\",\"resolution\":\"7777777777777777777777777777777777777777\",\"resolved\":[]},{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"squash\":\"2222222222222222222222222222222222222222\",\"integration\":\"3333333333333333333333333333333333333333\"}]}\n",
        ),
        (
            "one landing of a request squash",
            state(vec![], requested(zone("land"), "docs-fix"), None),
            "{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"request\":\"docs-fix\",\"squash\":\"2222222222222222222222222222222222222222\",\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"integration\":\"3333333333333333333333333333333333333333\"}\n",
        ),
        (
            "the newest member a request squash, in the batch form",
            state(vec![gitio()], requested(zone("land"), "docs-fix"), None),
            "{\"origin_at_start\":\"1111111111111111111111111111111111111111\",\"landings\":[{\"change_id\":\"zyxwvutsrqponmlkzyxwvutsrqponmlk\",\"zone\":\"gitio\",\"squash\":\"4444444444444444444444444444444444444444\",\"integration\":\"5555555555555555555555555555555555555555\"},{\"change_id\":\"klmnopqrstuvwxyzklmnopqrstuvwxyz\",\"zone\":\"land\",\"request\":\"docs-fix\",\"squash\":\"2222222222222222222222222222222222222222\",\"integration\":\"3333333333333333333333333333333333333333\"}]}\n",
        ),
    ];
    for (name, given, expected) in rows {
        assert_eq!(encode_landing_state(&given), expected, "{name}");
    }
}
