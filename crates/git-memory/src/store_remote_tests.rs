// codechi:test zut
use crate::test_files::TestFiles;

#[test]
fn remote_answers_gits_text_for_an_unknown_name() {
    let (git, _) = TestFiles::repo();
    for (code, stderr, unreachable) in [
        (128, "fatal: 'nosuchremote' does not appear to be a git repository\n\
               fatal: Could not read from remote repository.\n\n\
               Please make sure you have the correct access rights\n\
               and the repository exists.", true),
        (2, "error: No such remote 'nosuchremote'", false),
    ] {
        let error = git.lock().remote("nosuchremote", code).unwrap_err();
        assert_eq!(error.code, Some(code));
        assert_eq!(error.stderr, stderr, "code {code}");
        assert_eq!(error.is_unreachable(), unreachable, "code {code}");
    }
}
