// codechi:test zut
//! missing_items: an item with alternatives held by each, by neither, a list needing every item, rule order kept,
//! plain names, empty alternatives that never hold, and an empty list, each row reported on its own.

use super::missing_items;

fn list(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn missing_items_lists_each_item_no_readable_name_holds() {
    let rows = [
        ("a|b held by a", list(&["a|b"]), list(&["a"]), list(&[])),
        ("a|b held by b", list(&["a|b"]), list(&["b"]), list(&[])),
        ("a|b held by neither", list(&["a|b"]), list(&["c"]), list(&["a|b"])),
        ("a name and an item need both", list(&["docs", "a|b"]), list(&["a"]), list(&["docs"])),
        ("rule order kept", list(&["z", "a|b", "m"]), list(&[]), list(&["z", "a|b", "m"])),
        ("plain names unchanged", list(&["approval", "docs"]), list(&["docs"]), list(&["approval"])),
        ("a| held by a", list(&["a|"]), list(&["a"]), list(&[])),
        ("a lone | never held", list(&["|"]), list(&["", "|"]), list(&["|"])),
        ("an empty item never held", list(&[""]), list(&[""]), list(&[""])),
        ("no items", list(&[]), list(&["a"]), list(&[])),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(row, items, readable, expected)| {
            let actual = missing_items(items, readable);
            (actual != *expected).then(|| format!("{row}: expected {expected:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
