// codechi:test zut
//! item_alternatives: a plain name, three alternatives, a name and an empty one, empty ones around two names, a
//! lone `|`, `||` and an empty item, each row reported on its own.

use super::item_alternatives;

#[test]
fn item_alternatives_splits_each_item() {
    let rows: [(&str, &str, &[&str]); 7] = [
        ("a plain name", "approval", &["approval"]),
        ("three alternatives", "a|b|c", &["a", "b", "c"]),
        ("a name and an empty one", "a|", &["a"]),
        ("empty ones around two names", "|a||b", &["a", "b"]),
        ("a lone bar", "|", &[]),
        ("two bars", "||", &[]),
        ("an empty item", "", &[]),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(row, item, expected)| {
            let actual = item_alternatives(item);
            (actual != *expected).then(|| format!("{row}: expected {expected:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
