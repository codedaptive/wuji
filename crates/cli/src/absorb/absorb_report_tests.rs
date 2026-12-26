// codechi:test rit
use super::absorb_report;
use verbs::report::{ExitCode, Holder, OutValue};
use wuji_types::{AbsorbAnswer, Fold, Left, Oid};

#[test]
fn absorb_report_answers() {
    let oid = |s| Oid::parse(s).unwrap();
    let from = "1111111111111111111111111111111111111111";
    let to = "2222222222222222222222222222222222222222";
    let first = "3333333333333333333333333333333333333333";
    let first_new = "4444444444444444444444444444444444444444";
    let second = "5555555555555555555555555555555555555555";
    let second_new = "6666666666666666666666666666666666666666";
    let rule_left = vec![Left { path: "blocked".into(), start: None, count: None, why: "rule".into() }];
    let answer = AbsorbAnswer::Absorbed {
        from: oid(from), to: oid(to),
        folded: vec![
            Fold { path: "a".into(), start: 2, count: 1, commit: oid(first), into: oid(first_new) },
            Fold { path: "b".into(), start: 4, count: 2, commit: oid(second), into: oid(second_new) },
        ],
        left: vec![Left { path: "c".into(), start: Some(3), count: Some(1), why: "unowned".into() }],
    };
    let subject = |id: &Oid| if id == &oid(first_new) { "first".to_string() } else { "second".to_string() };
    let report = absorb_report(&answer, &rule_left, &subject, "done", Holder::Request);
    assert_eq!(report.verb, "absorb");
    assert_eq!(report.exit, ExitCode::Done);
    assert_eq!(report.outcome, "absorbed");
    assert_eq!(report.lines.len(), 4);
    for (line, prefix, suffix, full) in [
        (&report.lines[0], "folded a:2,1 into ", " first", first_new),
        (&report.lines[1], "folded b:4,2 into ", " second", second_new),
    ] {
        let short = line.strip_prefix(prefix).unwrap().strip_suffix(suffix).unwrap();
        assert!(short.len() == 12 && full.starts_with(short), "{line}");
    }
    assert_eq!(&report.lines[2..], ["left blocked: rule", "left c:3,1: unowned"]);
    assert_eq!(report.next, "ccwuji save \"<sentence>\"");
    let text = |s: &str| OutValue::Text(s.to_string());
    assert_eq!(report.fields, vec![
        ("from".into(), text(from)), ("to".into(), text(to)),
        ("folded".into(), OutValue::List(vec![
            OutValue::Object(vec![("path".into(), text("a")), ("start".into(), OutValue::Number(2)), ("count".into(), OutValue::Number(1)), ("commit".into(), text(first)), ("into".into(), text(first_new))]),
            OutValue::Object(vec![("path".into(), text("b")), ("start".into(), OutValue::Number(4)), ("count".into(), OutValue::Number(2)), ("commit".into(), text(second)), ("into".into(), text(second_new))]),
        ])),
        ("left".into(), OutValue::List(vec![
            OutValue::Object(vec![("path".into(), text("blocked")), ("start".into(), OutValue::Null), ("count".into(), OutValue::Null), ("why".into(), text("rule"))]),
            OutValue::Object(vec![("path".into(), text("c")), ("start".into(), OutValue::Number(3)), ("count".into(), OutValue::Number(1)), ("why".into(), text("unowned"))]),
        ])),
    ]);
    let clear = AbsorbAnswer::Absorbed { from: oid(from), to: oid(to), folded: vec![], left: vec![] };
    assert_eq!(absorb_report(&clear, &[], &subject, "done", Holder::Request).next, "done");
    let cases = [
        ("request nothing", Holder::Request, AbsorbAnswer::NothingToFold {
            left: vec![Left { path: "c".into(), start: Some(3), count: Some(1), why: "unowned".into() }],
        }, ExitCode::Refused, Some("this request"), Some(vec!["left blocked: rule", "left c:3,1: unowned", "nothing was folded"])),
        ("request own merge", Holder::Request, AbsorbAnswer::OwnMerge { commit: oid(first) }, ExitCode::Refused, Some("this request"), Some(vec!["left blocked: rule", "commit 333333333333 of this request has more than one parent, so absorb rewrites nothing; nothing moved"])),
        ("request mismatch", Holder::Request, AbsorbAnswer::Mismatch { paths: vec!["a".into()] }, ExitCode::Refused, Some("this request"), Some(vec!["left blocked: rule", "the rewritten commits do not match the fix at a; nothing moved"])),
        ("checkout own merge", Holder::Checkout, AbsorbAnswer::OwnMerge { commit: oid(first) }, ExitCode::Refused, Some("this checkout"), Some(vec!["commit 333333333333 of this checkout has more than one parent, so absorb rewrites nothing; nothing moved"])),
        ("checkout mismatch", Holder::Checkout, AbsorbAnswer::Mismatch { paths: vec!["a".into()] }, ExitCode::Refused, Some("this checkout"), None),
        ("checkout absorbed", Holder::Checkout, AbsorbAnswer::Absorbed { from: oid(first), to: oid(first), folded: vec![], left: vec![] }, ExitCode::Done, None, None),
    ];
    let mut failed = Vec::new();
    for (name, holder, answer, exit, owner, lines) in cases {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let left = if matches!(holder, Holder::Request) { &rule_left[..] } else { &[] };
            let report = absorb_report(&answer, left, &subject, "done", holder);
            assert_eq!(report.exit, exit, "{name}");
            assert_eq!(report.owner.as_deref(), owner, "{name}");
            if matches!(holder, Holder::Request) {
                assert_eq!(report.outcome, "refused", "{name}");
                assert_eq!(report.next, "ccwuji save \"<sentence>\"", "{name}");
            }
            if let Some(lines) = lines { assert_eq!(report.lines, lines, "{name}"); }
        }));
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
