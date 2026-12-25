// codechi:test zut
use std::path::PathBuf;

use verbs::report::{ExitCode, Report};
use wuji_types::{CheckoutRecord, Oid};

use super::with_listed_checkouts;

#[test]
fn each_checkout_is_listed_first_and_the_rest_of_the_answer_stands() {
    let checkout = |name: &str, parent: &str| {
        let record = CheckoutRecord {
            branch: format!("refs/heads/{name}"),
            parent: format!("refs/heads/{parent}"),
            base: Oid::parse(&"a".repeat(40)).expect("a valid oid"),
            paths: vec!["src".to_string()],
            actor: "ann".to_string(),
        };
        (PathBuf::from(format!("/w/{name}")), record)
    };
    let swept = |lines: &[&str]| Report {
        verb: "sweep".to_string(),
        exit: ExitCode::Done,
        outcome: "nothing-to-sweep".to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: None,
        next: "nothing to do".to_string(),
        fields: Vec::new(),
    };
    assert_eq!(
        with_listed_checkouts(swept(&["nothing to sweep"]), &[checkout("a", "main"), checkout("b", "a")]),
        swept(&["/w/a is a checkout of main on a", "/w/b is a checkout of a on b", "nothing to sweep"])
    );
    assert_eq!(with_listed_checkouts(swept(&["nothing to sweep"]), &[]), swept(&["nothing to sweep"]));
}
