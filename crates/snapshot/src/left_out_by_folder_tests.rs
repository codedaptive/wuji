// codechi:test zut
use crate::left_out_by_folder::left_out_by_folder;
use std::path::PathBuf;

/// (case, paths, extra folders, the paths left out).
type Row = (&'static str, Vec<&'static str>, Vec<&'static str>, Vec<&'static str>);

#[test]
fn left_out_by_folder_keeps_paths_under_left_out_folders_in_order_once() {
    let rows: Vec<Row> = vec![
        ("a top-level file is not left out", vec!["README.md"], vec![], vec![]),
        (
            "nested under each built-in name",
            vec!["target/debug/a", "x/node_modules/p/i.js", ".build/out.o"],
            vec![],
            vec!["target/debug/a", "x/node_modules/p/i.js", ".build/out.o"],
        ),
        ("a file named target is not under a folder", vec!["target", "src/target"], vec![], vec![]),
        ("an extra folder", vec!["gen/a.rs"], vec!["gen"], vec!["gen/a.rs"]),
        ("without the extra folder", vec!["gen/a.rs"], vec![], vec![]),
        ("a multi-part extra folder", vec!["x/build/out/y"], vec!["build/out"], vec!["x/build/out/y"]),
        ("a multi-part name's parts must be contiguous", vec!["build/y/out/z"], vec!["build/out"], vec![]),
        ("an empty name matches nothing", vec!["a/b"], vec![""], vec![]),
        ("empty parts inside a name are dropped", vec!["x/build/out/y"], vec!["build//out"], vec!["x/build/out/y"]),
        ("a name is not a prefix of a part", vec!["targets/a", "gen2/b"], vec!["gen"], vec![]),
        ("no paths", vec![], vec!["gen"], vec![]),
        ("each path once", vec!["target/a", "target/a"], vec![], vec!["target/a"]),
        (
            "order kept",
            vec!["src/main.rs", "node_modules/z", "gen/b", "README.md", "target/a"],
            vec!["gen"],
            vec!["node_modules/z", "gen/b", "target/a"],
        ),
    ];
    for (name, paths, extra, expected) in rows {
        let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
        let extra: Vec<String> = extra.into_iter().map(String::from).collect();
        let expected: Vec<PathBuf> = expected.into_iter().map(PathBuf::from).collect();
        assert_eq!(left_out_by_folder(&paths, &extra), expected, "{name}");
    }
}
