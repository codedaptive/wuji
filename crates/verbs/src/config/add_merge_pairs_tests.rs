// codechi:test zut
use super::decode_config_tests::with;
use super::{add_merge_pairs, decode_config};

#[test]
fn add_merge_pairs_extends_the_json_map_or_refuses() {
    type Row<'a> = (Option<Result<&'a [(&'a str, &'a str)], &'a str>>, Result<&'a [(&'a str, &'a str)], &'a str>);
    let rows: &[Row] = &[
        (None, Ok(&[("test.toml", "job")])),
        (Some(Ok(&[])), Ok(&[("test.toml", "job")])),
        (
            Some(Ok(&[("jin.toml", "check"), ("ci/jobs.toml", "job")])),
            Ok(&[("ci/jobs.toml", "job"), ("jin.toml", "check"), ("test.toml", "job")]),
        ),
        (Some(Err("expected [merge]")), Err("expected [merge]")),
        (
            Some(Ok(&[("../jin.toml", "check")])),
            Err(r#"invalid merge.union_tables entry "../jin.toml" = "check""#),
        ),
        (Some(Ok(&[("C:jin.toml", "check")])), Err(r#"invalid merge.union_tables entry "C:jin.toml" = "check""#)),
        (Some(Ok(&[("jin.toml", " ")])), Err(r#"invalid merge.union_tables entry "jin.toml" = " ""#)),
        (Some(Ok(&[("test.toml", "check")])), Err(r#"duplicate merge.union_tables file "test.toml""#)),
        (
            Some(Ok(&[("jin.toml", "check"), ("jin.toml", "check")])),
            Err(r#"duplicate merge.union_tables file "jin.toml""#),
        ),
    ];
    let owned = |pairs: &[(&str, &str)]| -> Vec<(String, String)> {
        pairs.iter().map(|(file, table)| (file.to_string(), table.to_string())).collect()
    };
    for (toml, expected) in rows {
        let mut config = decode_config(&with("formatter", r#"null,"merge":{"union_tables":{"test.toml":"job"}}"#)).unwrap();
        let given = toml.map(|read| read.map(owned).map_err(str::to_string));
        let added: Result<Vec<(String, String)>, String> =
            add_merge_pairs(&mut config, given).map(|()| config.merge.union_tables.into_iter().collect());
        assert_eq!(added, expected.map(owned).map_err(str::to_string), "{toml:?}");
    }
}
