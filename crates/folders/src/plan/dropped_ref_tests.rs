// codechi:test zut
//! Dropped ref names, and a bad zone or request refused.

use super::dropped_ref;

#[test]
fn dropped_ref_names_or_refuses() {
    let rows: [(&str, &str, Result<&str, &str>); 3] = [
        ("folders", "rf5", Ok("refs/wuji/dropped/folders/rf5/op-7/branch")),
        (".z", "r1", Err("zone name \".z\" starts with '.' or '-'")),
        ("folders", "a..b", Err("request name \"a..b\" holds \"..\"")),
    ];
    for (zone, request, expected) in rows {
        let got = dropped_ref(zone, request, "op-7", "branch").map_err(|err| err.reason);
        assert_eq!(got.as_deref().map_err(String::as_str), expected, "{zone} {request}");
    }
}
