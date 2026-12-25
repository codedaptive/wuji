// codechi:test zut
use crate::partner::Partner;
use crate::record_first_partners::record_first_partners;
use wuji_types::Oid;

fn partner(zone: &str, request: Option<&str>, tip: &str) -> Partner {
    Partner { zone: zone.into(), request: request.map(String::from), tip: Oid::parse(tip).unwrap() }
}

#[test]
fn orders_record_first_then_caller_order() {
    let a = partner("a", None, "1111111111111111111111111111111111111111");
    let a_moved = partner("a", None, "2222222222222222222222222222222222222222");
    let a_other = partner("a", None, "3333333333333333333333333333333333333333");
    let b = partner("b", None, "4444444444444444444444444444444444444444");
    let c = partner("c", None, "5555555555555555555555555555555555555555");
    let d = partner("d", None, "6666666666666666666666666666666666666666");
    let request = partner("a", Some("work"), "7777777777777777777777777777777777777777");
    let rows = [
        ("reordered", vec![a.clone(), b.clone()], vec![b.clone(), a.clone()], vec![a.clone(), b.clone()]),
        ("moved tip", vec![a.clone(), b.clone()], vec![b.clone(), a_moved.clone()], vec![a_moved.clone(), b.clone()]),
        ("new partner", vec![a.clone(), b.clone()], vec![c.clone(), b.clone(), a.clone()], vec![a.clone(), b.clone(), c.clone()]),
        ("two new partners", vec![a.clone(), b.clone()], vec![d.clone(), b.clone(), c.clone(), a.clone()], vec![a.clone(), b.clone(), d.clone(), c.clone()]),
        ("dropped", vec![a.clone(), b.clone()], vec![b.clone()], vec![b.clone()]),
        ("zone and request distinguished", vec![a.clone(), request.clone()], vec![request.clone(), a_moved.clone()], vec![a_moved.clone(), request.clone()]),
        ("duplicates use first unused", vec![a.clone(), a.clone(), b.clone()], vec![a_moved.clone(), b.clone(), a_other.clone()], vec![a_moved.clone(), a_other.clone(), b.clone()]),
        ("unmatched duplicate dropped", vec![a.clone(), a.clone(), b.clone()], vec![b.clone(), a_moved.clone()], vec![a_moved.clone(), b.clone()]),
    ];
    let wrong: Vec<String> = rows.into_iter().filter_map(|(name, recorded, current, expected)| {
        let got = record_first_partners(&recorded, &current);
        (got != expected).then(|| format!("{name}: expected {expected:?}, got {got:?}"))
    }).collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}
