// codechi:test zut
use crate::GitError;

#[test]
fn is_identity_unknown_matches_git_stderr() {
    let cases = [
        ("author", "Author identity unknown", None, true),
        ("committer", "Committer identity unknown", None, true),
        ("email", "unable to auto-detect email address", None, true),
        ("name", "empty ident name", None, true),
        ("author prompt", "Author identity unknown\n\n*** Please tell me who you are.\n", Some(128), true),
        ("committer prompt", "Committer identity unknown\n\n*** Please tell me who you are.\n", Some(128), true),
        (
            "email detection failure",
            "*** Please tell me who you are.\n\nfatal: unable to auto-detect email address (got 'user@host.(none)')\n",
            Some(128),
            true,
        ),
        ("empty name failure", "fatal: empty ident name (for <user@example.org>) not allowed\n", Some(128), true),
        ("unrelated", "fatal: not a git repository", Some(128), false),
        ("empty", "", None, false),
    ];
    for (name, stderr, code, expected) in cases {
        let error = GitError { args: vec!["commit".into()], code, stderr: stderr.into() };
        assert_eq!(error.is_identity_unknown(), expected, "{name}");
    }
}
