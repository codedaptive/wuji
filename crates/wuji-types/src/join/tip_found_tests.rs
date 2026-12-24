// codechi:test zut
use crate::{tip_found, JoinError, Oid};

#[test]
fn tip_found_answers_the_found_id_and_refuses_a_missing_tip_naming_it() {
    let id = Oid::parse("3333333333333333333333333333333333333333").unwrap();
    let rows: [(&str, Option<Oid>, &str, Result<Oid, JoinError>); 3] = [
        ("found by ref", Some(id.clone()), "refs/heads/topic", Ok(id.clone())),
        ("missing ref", None, "refs/heads/topic", Err(JoinError::TipMissing("refs/heads/topic".to_string()))),
        (
            "missing id",
            None,
            "4444444444444444444444444444444444444444",
            Err(JoinError::TipMissing("4444444444444444444444444444444444444444".to_string())),
        ),
    ];
    for (row, found, tip, expected) in rows {
        assert_eq!(tip_found(found, tip), expected, "row {row}");
    }
}
