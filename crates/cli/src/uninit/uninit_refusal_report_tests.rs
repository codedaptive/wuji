// codechi:test zut
use super::{uninit_refusal_report, UninitFinding};
use verbs::report::{ExitCode, OutValue, Report};

#[test]
fn uninit_refusal_report_cases() {
    let [first, second] = [
        UninitFinding { check: 2, name: "req/z/r".into(), line: "req/z/r has work its zone does not hold".into(), next: "cd /r, then ccwuji join".into() },
        UninitFinding { check: 4, name: "zone/z".into(), line: "zone/z has joined work that origin does not hold".into(), next: "another next".into() },
    ];
    assert_eq!(uninit_refusal_report(&first, &[second]), Report {
        verb: "uninit".into(), exit: ExitCode::Refused, outcome: "work-left".into(), owner: None,
        lines: vec!["req/z/r has work its zone does not hold".into(), "zone/z has joined work that origin does not hold".into()],
        next: "cd /r, then ccwuji join".into(), fields: vec![("findings".into(), OutValue::List(vec![
            OutValue::Object(vec![("check".into(), OutValue::Number(2)), ("name".into(), OutValue::Text("req/z/r".into())), ("line".into(), OutValue::Text("req/z/r has work its zone does not hold".into()))]),
            OutValue::Object(vec![("check".into(), OutValue::Number(4)), ("name".into(), OutValue::Text("zone/z".into())), ("line".into(), OutValue::Text("zone/z has joined work that origin does not hold".into()))]),
        ]))],
    });
}
