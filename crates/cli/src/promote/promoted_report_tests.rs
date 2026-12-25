// codechi:test zut
use land::Promoted::{Held, Moved, Pushed};
use wuji_types::Oid;

use super::promoted_report;
use crate::report::{ExitCode, OutValue::{Bool, Null, Text}};

#[test]
fn promoted_report_cases() {
    const OLD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const NEW: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let old = Oid::parse(OLD).unwrap();
    let tip = Oid::parse(NEW).unwrap();
    for (answer, outcome, line, from, pushed) in [
        (
            Moved { from: Some(old.clone()), to: tip.clone(), pushed: true },
            "promoted",
            "main moved from aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa to bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb and pushed",
            Text(OLD.into()), true,
        ),
        (
            Moved { from: Some(old.clone()), to: tip.clone(), pushed: false },
            "promoted",
            "main moved from aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa to bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb and already on hub",
            Text(OLD.into()), false,
        ),
        (
            Moved { from: None, to: tip.clone(), pushed: true },
            "promoted",
            "main moved from nothing to bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb and pushed",
            Null, true,
        ),
        (
            Pushed { from: Some(old), to: tip.clone() },
            "pushed",
            "main already holds bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb here; pushed to hub from aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            Text(OLD.into()), true,
        ),
        (
            Pushed { from: None, to: tip.clone() },
            "pushed",
            "main already holds bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb here; pushed to hub from nothing",
            Null, true,
        ),
        (
            Held { to: tip },
            "held",
            "main already holds bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, here and on hub; nothing moved or pushed",
            Text(NEW.into()), false,
        ),
    ] {
        let report = promoted_report(&answer, "main", "hub");
        assert_eq!(report.verb, "promote");
        assert_eq!(report.exit, ExitCode::Done);
        assert_eq!(report.outcome, outcome, "{answer:?}");
        assert_eq!(report.lines, [line]);
        assert_eq!(report.owner, None);
        assert_eq!(report.next, "nothing to do");
        assert_eq!(report.fields, [
            ("branch".into(), Text("main".into())),
            ("from".into(), from),
            ("to".into(), Text(NEW.into())),
            ("pushed".into(), Bool(pushed)),
        ]);
    }
}
