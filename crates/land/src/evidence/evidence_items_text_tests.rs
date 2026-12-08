//! evidence_items_text: plain names, a name and an item with alternatives, three alternatives, an empty alternative
//! and no items, each row reported on its own.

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
        ("an empty alternative", list(&["a|"]), "one of a"),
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
