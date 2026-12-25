// codechi:test zut
use crate::merge_tree_args::merge_tree_args;
use wuji_types::Oid;

const ATTR: &str = "1111111111111111111111111111111111111111";
const BASE: &str = "2222222222222222222222222222222222222222";
const OURS: &str = "3333333333333333333333333333333333333333";
const THEIRS: &str = "4444444444444444444444444444444444444444";

#[test]
fn builds_merge_tree_args() {
    let oid = |text: &str| Oid::parse(text).unwrap();
    let cases: [(&str, Option<Oid>, Vec<&str>); 2] = [
        (
            "without merge base",
            None,
            vec![
                "--attr-source=1111111111111111111111111111111111111111",
                "merge-tree",
                "--write-tree",
                "-z",
                "--name-only",
                "3333333333333333333333333333333333333333",
                "4444444444444444444444444444444444444444",
            ],
        ),
        (
            "with merge base",
            Some(oid(BASE)),
            vec![
                "--attr-source=1111111111111111111111111111111111111111",
                "merge-tree",
                "--write-tree",
                "-z",
                "--name-only",
                "--merge-base=2222222222222222222222222222222222222222",
                "3333333333333333333333333333333333333333",
                "4444444444444444444444444444444444444444",
            ],
        ),
    ];
    for (name, merge_base, expected) in cases {
        let args = merge_tree_args(&oid(ATTR), merge_base.as_ref(), &oid(OURS), &oid(THEIRS));
        assert_eq!(args, expected, "{name}");
    }
}
