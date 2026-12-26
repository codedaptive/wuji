// codechi:test zit

#[test]
fn run_folder_new_rejects_invalid_or_identical_branch_names() {
    let fixture = crate::support::Fixture::plain();
    let before = fixture.log();
    for (parent, branch, exit, outcome, reason) in [
        ("bad..parent", "topic", 2, "usage", Some("bad..parent is not a valid branch name")),
        ("main", "bad..branch", 2, "usage", Some("bad..branch is not a valid branch name")),
        ("main", "main", 3, "refused", None),
    ] {
        let report = fixture.report(
            &["--json", "--actor", "ops", "folder", "new", "../work", "--parent", parent, "--branch", branch, "--paths", "."],
            "folder",
            exit,
            outcome,
        );
        if let Some(reason) = reason {
            assert_eq!(report.strings("lines")[0], reason);
        }
        assert!(!fixture.root.join("work").exists(), "{parent} {branch}");
        assert_eq!(fixture.log(), before, "{parent} {branch}");
    }
}
