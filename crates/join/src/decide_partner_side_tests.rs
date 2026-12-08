//! decide_partner_side: each rule as a row, `joined or gone` ahead of the own-work rule, and the near misses of
//! the own-work rule (another request, another zone, one trailer alone, the cut) as the branch tip.

use crate::decide_partner_side::decide_partner_side;
use oplog::WujiTrailers;

fn trailers(request: Option<&str>, zone: Option<&str>) -> WujiTrailers {
    WujiTrailers { change_id: None, request: request.map(String::from), zone: zone.map(String::from) }
}

/// One case: name, branch exists, zone holds the branch tip, the side's trailers, the joining (zone, request), the
/// expected answer.
type Row<'a> = (&'a str, bool, bool, Vec<WujiTrailers>, Option<(&'a str, &'a str)>, Option<&'a str>);

#[test]
fn decides_each_rule_in_order() {
    let own = || trailers(Some("zit"), Some("zit-zone"));
    let joining = Some(("zit-zone", "zit"));
    let rows: [Row; 10] = [
        ("branch gone", false, false, vec![], joining, Some("joined or gone")),
        ("branch gone, at the cut", false, false, vec![], None, Some("joined or gone")),
        ("zone holds the branch tip", true, true, vec![], joining, Some("joined or gone")),
        ("zone holds the branch tip, own work", true, true, vec![own()], joining, Some("joined or gone")),
        ("own work", true, false, vec![trailers(None, None), own()], joining, Some("holds this request's own work")),
        ("own work at the cut", true, false, vec![own()], None, None),
        ("another request's work", true, false, vec![trailers(Some("other"), Some("zit-zone"))], joining, None),
        ("another zone's request", true, false, vec![trailers(Some("zit"), Some("other"))], joining, None),
        ("request trailer alone", true, false, vec![trailers(Some("zit"), None)], joining, None),
        ("no trailers", true, false, vec![trailers(None, None)], joining, None),
    ];
    let wrong: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, branch, holds, side, joining, expected)| {
            let got = decide_partner_side(branch, holds, &side, joining);
            (got != expected).then(|| format!("{name}: expected {expected:?}, got {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
