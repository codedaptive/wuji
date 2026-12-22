// codechi:test zut
//! evidence_items_text: plain names, a name and an item with alternatives, three alternatives, one name and an
//! empty one, one such item beside a plain name, a lone `|`, `||` and no items, each row reported on its own.

use super::evidence_items_text;

fn list(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

#[test]
fn evidence_items_text_reads_each_list() {
    let rows = [
        ("plain names", list(&["approval", "ccjin-proven"]), "approval, ccjin-proven"),
        ("a name and an item", list(&["approval", "ccjin-proven|g7-passed"]), "approval; one of ccjin-proven, g7-passed"),
        ("three alternatives", list(&["a|b|c"]), "one of a, b, c"),
        ("one name and an empty one", list(&["a|"]), "a"),
        ("one name beside a plain name", list(&["a|", "approval"]), "a, approval"),
        ("a lone bar", list(&["|"]), "|"),
        ("two bars", list(&["||"]), "||"),
        ("no items", list(&[]), ""),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(row, items, expected)| {
            let actual = evidence_items_text(items);
            (actual != *expected).then(|| format!("{row}: expected {expected:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
