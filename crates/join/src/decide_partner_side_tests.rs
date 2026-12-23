use crate::decide_partner_side::decide_partner_side;
use wuji_types::WujiTrailers;

fn trailers(request: Option<&str>, zone: Option<&str>) -> WujiTrailers {
    WujiTrailers { change_id: None, request: request.map(String::from), zone: zone.map(String::from) }
}

type Row<'a> = (&'a str, bool, bool, Vec<WujiTrailers>, bool, (&'a str, &'a str), Option<&'a str>);

#[test]
fn decides_each_rule_in_order() {
    let own = || trailers(Some("zit"), Some("zit-zone"));
    let joining = ("zit-zone", "zit");
    let unreadable_why = Some("holds a commit whose trailers cannot be read");
    let rows: [Row; 13] = [
        ("branch gone", false, false, vec![], false, joining, Some("joined or gone")),
        ("branch gone, unreadable", false, false, vec![], true, joining, Some("joined or gone")),
        ("zone holds the branch tip", true, true, vec![], false, joining, Some("joined or gone")),
        ("zone holds the branch tip, own work", true, true, vec![own()], false, joining, Some("joined or gone")),
        ("zone holds the branch tip, unreadable", true, true, vec![], true, joining, Some("joined or gone")),
        ("own work", true, false, vec![trailers(None, None), own()], false, joining, Some("holds this request's own work")),
        ("own work and unreadable", true, false, vec![own()], true, joining, Some("holds this request's own work")),
        ("unreadable alone", true, false, vec![], true, joining, unreadable_why),
        ("unreadable beside another request's work", true, false, vec![trailers(Some("other"), Some("zit-zone"))], true, joining, unreadable_why),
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
