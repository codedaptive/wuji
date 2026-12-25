// codechi:test zit
use ccvcslib::Revision;

use crate::nested_pins_from_vcs::nested_pins_from_vcs;
use wuji_types::{NestedPin, Oid};

fn vcs_pin(path: &str, revision: &str) -> ccvcslib::NestedPin {
    ccvcslib::NestedPin { path: path.into(), revision: Revision(revision.into()) }
}

fn pin(path: &str, commit: &str) -> NestedPin {
    NestedPin { path: path.into(), commit: Oid::parse(commit).unwrap() }
}

#[test]
fn converts_nested_pins() {
    let cases = [
        (
            "two pins keep their order",
            vec![
                vcs_pin("z/inner", "0123456789abcdef0123456789abcdef01234567"),
                vcs_pin("a", "89abcdef0123456789abcdef0123456789abcdef"),
            ],
            Some(vec![
                pin("z/inner", "0123456789abcdef0123456789abcdef01234567"),
                pin("a", "89abcdef0123456789abcdef0123456789abcdef"),
            ]),
        ),
        ("empty", vec![], Some(vec![])),
        (
            "revision not an id",
            vec![vcs_pin("a", "89abcdef0123456789abcdef0123456789abcdef"), vcs_pin("b", "abc")],
            None,
        ),
    ];
    for (name, pins, expected) in cases {
        let actual = nested_pins_from_vcs(pins);
        match expected {
            Some(pins) => assert_eq!(actual.unwrap_or_else(|err| panic!("{name}: {err}")), pins, "{name}"),
            None => {
                let err = actual.expect_err(name);
                assert_eq!(err.code, None, "{name}");
                assert_eq!(err.args, Vec::<String>::new(), "{name}");
            }
        }
    }
}
