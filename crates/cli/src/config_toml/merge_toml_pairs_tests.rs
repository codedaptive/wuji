// codechi:test zut
use super::merge_toml_pairs;

#[test]
fn merge_toml_pairs_in_file_order_or_refused() {
    let unsupported = "only merge.union_tables is supported in config.toml";
    let rows: &[(&str, Result<&[(&str, &str)], &str>)] = &[
        (
            "[merge]\nunion_tables = { \"test.toml\" = \"job\", \"jin.toml\" = \"check\" }",
            Ok(&[("test.toml", "job"), ("jin.toml", "check")]),
        ),
        (
            "[merge.union_tables]\n\"test.toml\" = \"job\"\n\"ci/jobs.toml\" = \"check\"",
            Ok(&[("test.toml", "job"), ("ci/jobs.toml", "check")]),
        ),
        ("", Err("expected [merge]")),
        ("[merge]\nunion_tables = 1", Err("expected merge.union_tables")),
        ("[merge]\nother = {}", Err("expected merge.union_tables")),
        ("[merge]\nunion_tables = {}\nother = {}", Err(unsupported)),
        ("[merge]\nunion_tables = {}\n[other]", Err(unsupported)),
        ("[merge]\nunion_tables = { file = false }", Err("merge.union_tables needs string values")),
    ];
    for (text, expected) in rows {
        let expected = expected
            .map(|pairs| pairs.iter().map(|(file, table)| (file.to_string(), table.to_string())).collect::<Vec<_>>())
            .map_err(str::to_string);
        assert_eq!(merge_toml_pairs(text), expected, "{text}");
    }
    assert!(merge_toml_pairs("[merge").is_err());
}
