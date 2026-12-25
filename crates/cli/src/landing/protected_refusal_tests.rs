// codechi:test rit
//! protected_refusal: a protected ref's move is refused (exit 3) naming the ref, its protector and the move: a move
//! from an oid, a move from nothing, a delete.

use wuji_types::Oid;

use super::protected_refusal;
use crate::report::shell_word_for;
use verbs::report::{fill_next_words,ExitCode, Report};

#[test]
fn protected_refusal_names_the_ref_its_protector_and_the_move() {
    let oid = |hex: &str| Oid::parse(hex).unwrap();
    let a = "1111111111111111111111111111111111111111";
    let b = "2222222222222222222222222222222222222222";
    let rows = [
        (
            "a move",
            Some(oid(a)),
            oid(b),
            "refs/heads/main is protected by the publish guard: moving it from 1111111111111111111111111111111111111111 \
             to 2222222222222222222222222222222222222222 is not a fast-forward, so nothing moved",
        ),
        (
            "a move from nothing",
            None,
            oid(b),
            "refs/heads/main is protected by the publish guard: moving it from nothing to \
             2222222222222222222222222222222222222222 is not a fast-forward, so nothing moved",
        ),
        (
            "a delete",
            Some(oid(a)),
            oid(&"0".repeat(40)),
            "refs/heads/main is protected by the publish guard: deleting it is refused",
        ),
    ];
    for (name, current, new, line) in rows {
        let expected = Report {
            verb: "land".to_string(),
            exit: ExitCode::Refused,
            outcome: "refused".to_string(),
            lines: vec![line.to_string()],
            owner: Some("whoever publishes this repository".to_string()),
            next: "find what moved refs/heads/main with ccwuji log --ref refs/heads/main, then repeat".to_string(),
            fields: Vec::new(),
        };
        assert_eq!(
            protected_refusal("land", "refs/heads/main", current.as_ref(), &new, "the publish guard"),
            expected,
            "{name}"
        );
    }
    let spaced = protected_refusal("land", "refs/heads/my main", None, &oid(b), "the publish guard");
    assert_eq!(
        fill_next_words(&spaced.next, |word| shell_word_for(word, false)),
        "find what moved refs/heads/my main with ccwuji log --ref 'refs/heads/my main', then repeat"
    );
}
