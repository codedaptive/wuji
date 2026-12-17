// codechi:test rit
//! mismatch_answer: each row the expected tree, the rewritten tip's tree, the differing paths and the answer, from
//! SPEC-join WO-join-10's "The check": equal trees pass, differing trees answer Mismatch {paths}.

use super::{mismatch_answer, AbsorbAnswer};
use gitio::Oid;
use std::path::PathBuf;

fn oid(hex: &str) -> Oid {
    Oid::parse(hex).unwrap()
}

#[test]
fn only_differing_trees_answer_mismatch_with_their_paths() {
    let expected = oid("1111111111111111111111111111111111111111");
    let other = oid("2222222222222222222222222222222222222222");
    let rows = [
        ("equal trees", expected.clone(), Vec::new(), None),
        (
            "trees that differ at two paths",
            other,
            vec![PathBuf::from("story"), PathBuf::from("notes/later")],
            Some(AbsorbAnswer::Mismatch { paths: vec!["story".to_string(), "notes/later".to_string()] }),
        ),
    ];
    for (name, actual, differing, answer) in rows {
        assert_eq!(mismatch_answer(&expected, &actual, &differing), answer, "{name}");
    }
}
