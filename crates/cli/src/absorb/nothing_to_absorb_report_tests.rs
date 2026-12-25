// codechi:test zit
use super::nothing_to_absorb_report;
use verbs::report::ExitCode;

#[test]
fn nothing_to_absorb_report_says_so_then_the_cap_lines() {
    let cap = "not saved: big.bin is 9 bytes, over the size cap of 8 bytes".to_string();
    let report = nothing_to_absorb_report(vec![cap.clone()], "ccwuji join");
    assert_eq!(report.verb, "absorb");
    assert_eq!(report.exit, ExitCode::Done);
    assert_eq!(report.lines, vec!["nothing to absorb".to_string(), cap]);
    assert_eq!(report.next, "ccwuji join");
}
