//! decide_partner_side: each rule as a row, in order (`joined or gone`, then the own-work rule, then the
//! unreadable-commit rule), and the near misses of the own-work rule (another request, another zone, one trailer
//! alone, the cut) and of the unreadable-commit rule (the cut) as the branch tip.

use crate::decide_partner_side::decide_partner_side;
use oplog::WujiTrailers;

fn trailers(request: Option<&str>, zone: Option<&str>) -> WujiTrailers {
    WujiTrailers { change_id: None, request: request.map(String::from), zone: zone.map(String::from) }
}

/// One case: name, branch exists, zone holds the branch tip, the side's trailers, a side commit unreadable, the
/// joining (zone, request), the expected answer.
type Row<'a> = (&'a str, bool, bool, Vec<WujiTrailers>, bool, Option<(&'a str, &'a str)>, Option<&'a str>);

#[test]
fn decides_each_rule_in_order() {
    let own = || trailers(Some("zit"), Some("zit-zone"));
    let joining = Some(("zit-zone", "zit"));
    let unreadable_why = Some("holds a commit whose trailers cannot be read");
    let rows: [Row; 17] = [
        ("branch gone", false, false, vec![], false, joining, Some("joined or gone")),
        ("branch gone, at the cut", false, false, vec![], false, None, Some("joined or gone")),
        ("branch gone, unreadable", false, false, vec![], true, joining, Some("joined or gone")),
        ("zone holds the branch tip at the cut", true, true, vec![], false, None, None),
        ("zone holds the branch tip", true, true, vec![], false, joining, Some("joined or gone")),
        ("zone holds the branch tip, own work", true, true, vec![own()], false, joining, Some("joined or gone")),
        ("zone holds the branch tip, unreadable", true, true, vec![], true, joining, Some("joined or gone")),
        ("own work", true, false, vec![trailers(None, None), own()], false, joining, Some("holds this request's own work")),
        ("own work at the cut", true, false, vec![own()], false, None, None),
        ("own work and unreadable", true, false, vec![own()], true, joining, Some("holds this request's own work")),
        ("unreadable alone", true, false, vec![], true, joining, unreadable_why),
        ("unreadable beside another request's work", true, false, vec![trailers(Some("other"), Some("zit-zone"))], true, joining, unreadable_why),
        ("unreadable at the cut", true, false, vec![], true, None, None),
        ("another request's work", true, false, vec![trailers(Some("other"), Some("zit-zone"))], false, joining, None),
        ("another zone's request", true, false, vec![trailers(Some("zit"), Some("other"))], false, joining, None),
        ("request trailer alone", true, false, vec![trailers(Some("zit"), None)], false, joining, None),
        ("no trailers", true, false, vec![trailers(None, None)], false, joining, None),
    ];
    let wrong: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, branch, holds, side, unreadable, joining, expected)| {
            let got = decide_partner_side(branch, holds, &side, unreadable, joining);
            (got != expected).then(|| format!("{name}: expected {expected:?}, got {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
