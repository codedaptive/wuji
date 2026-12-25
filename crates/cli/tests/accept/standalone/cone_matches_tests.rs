// codechi:test zut
use super::cone_matches::cone_matches;

fn checkout(own: usize, extra: &[&str]) -> Vec<String> {
    let own = (0..own).map(|n| format!("edit/a/{n:03}.txt"));
    let deps = (0..100).map(|n| format!("deps/{n:03}.txt"));
    own.chain(deps).chain(extra.iter().map(|path| path.to_string())).collect()
}

#[test]
fn only_the_exact_cone_matches() {
    let rows: [(&str, &[&str], Vec<String>, bool); 5] = [
        ("the good cone", &["deps", "edit/a"], checkout(20, &["root.txt"]), true),
        ("wrong listed paths", &["deps", "edit/b"], checkout(20, &["root.txt"]), false),
        ("wrong own count", &["deps", "edit/a"], checkout(19, &["root.txt"]), false),
        ("a stray path", &["deps", "edit/a"], checkout(20, &["root.txt", "other/000.txt"]), false),
        ("no root.txt", &["deps", "edit/a"], checkout(20, &[]), false),
    ];
    for (row, listed, files, matches) in rows {
        let listed: Vec<String> = listed.iter().map(|path| path.to_string()).collect();
        let result = cone_matches(&listed, &files, "a");
        assert_eq!(result.is_ok(), matches, "row {row}: {result:?}");
    }
}
