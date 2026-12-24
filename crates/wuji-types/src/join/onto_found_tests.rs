// codechi:test zut
use crate::{onto_found, JoinError, Oid};

#[test]
fn onto_found_passes_a_found_onto_and_refuses_a_missing_one_naming_it() {
    let onto = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let other = Oid::parse("2222222222222222222222222222222222222222").unwrap();
    let rows: [(&str, Option<Oid>, Result<(), JoinError>); 3] = [
        ("found as itself", Some(onto.clone()), Ok(())),
        ("found as another id", Some(other), Ok(())),
        ("missing", None, Err(JoinError::OntoMissing(onto.clone()))),
    ];
    for (row, found, expected) in rows {
        assert_eq!(onto_found(found, &onto), expected, "row {row}");
    }
}
