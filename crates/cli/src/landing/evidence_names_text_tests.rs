// codechi:test zut
//! evidence_names_text: no names, plain names, one name with alternatives and a mix, each row reported on its own;
//! the expected text is written out from land::evidence_items_text's contract (SPEC-land 10 "In text").

use super::evidence_names_text;

fn list(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

#[test]
fn evidence_names_text_reads_names_only_with_alternatives() {
    let rows = [
        ("no names", list(&[]), None),
        ("plain names", list(&["approval", "ccjin-proven"]), None),
        ("one name with alternatives", list(&["ccjin-proven|g7-passed"]), Some("one of ccjin-proven, g7-passed")),
        (
            "a mix",
            list(&["approval", "ccjin-proven|g7-passed"]),
            Some("approval; one of ccjin-proven, g7-passed"),
        ),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(row, names, expected)| {
            let actual = evidence_names_text(names);
            (actual.as_deref() != *expected).then(|| format!("{row}: expected {expected:?}, got {actual:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
