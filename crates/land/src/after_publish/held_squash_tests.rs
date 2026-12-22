// codechi:test zut

use super::{held_squash, SquashOfRead};
use gitio::Oid;

#[test]
fn held_squash_returns_only_the_squash_whose_source_is_held() {
    let squash = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let source = Oid::parse("2222222222222222222222222222222222222222").unwrap();
    let replay = Oid::parse("3333333333333333333333333333333333333333").unwrap();
    for (name, read, expected) in [
        ("not publishing", SquashOfRead::NotPublishing, None),
        ("missing", SquashOfRead::Missing, None),
        ("not held", SquashOfRead::Found { commit: source.clone(), held: None }, None),
        (
            "held replay",
            SquashOfRead::Found { commit: source.clone(), held: Some(replay) },
            Some(Oid::parse("1111111111111111111111111111111111111111").unwrap()),
        ),
        ("superseded", SquashOfRead::Superseded { commit: source }, None),
    ] {
        assert_eq!(held_squash(&squash, &read), expected, "{name}");
    }
}
