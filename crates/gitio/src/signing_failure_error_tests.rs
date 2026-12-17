// codechi:test zit
use crate::signing_failure_error::signing_failure_error;
use crate::GitError;

#[test]
fn signing_failure_error_cases() {
    let cases = [
        ("no output", "", "could not sign the commit"),
        ("one line", "error: no key\n", "could not sign the commit: error: no key\n"),
        ("two lines", "a\nb\n", "could not sign the commit: a\nb\n"),
        ("spaces kept", "  padded  ", "could not sign the commit:   padded  "),
    ];
    for (name, output, stderr) in cases {
        assert_eq!(
            signing_failure_error(output),
            GitError { args: Vec::new(), code: None, stderr: stderr.into() },
            "{name}"
        );
    }
}
