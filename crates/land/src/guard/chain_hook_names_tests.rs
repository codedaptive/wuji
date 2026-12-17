// codechi:test zut
//! chain_hook_names: githooks(5) order, Wuji's two dropped, other names ignored.

use super::chain_hook_names::chain_hook_names;

#[test]
fn keeps_git_hook_names_in_order_without_the_guards_two() {
    let cases: [(&[&str], &[&str]); 5] = [
        (&[], &[]),
        (&["post-merge", "pre-commit", "commit-msg"], &["pre-commit", "commit-msg", "post-merge"]),
        (&["pre-push", "reference-transaction"], &[]),
        (&["pre-push", "pre-commit", "reference-transaction"], &["pre-commit"]),
        (&["README", "pre-commit.sample", "not-a-hook", "post-checkout"], &["post-checkout"]),
    ];
    for (files, want) in cases {
        let files: Vec<String> = files.iter().map(|f| f.to_string()).collect();
        assert_eq!(chain_hook_names(&files), want, "files {files:?}");
    }
}
