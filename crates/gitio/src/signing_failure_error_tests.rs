// codechi:test zit
use crate::signing_failure_error::signing_failure_error;
use wuji_types::{GitError, SigningFailed};

#[test]
fn signing_failure_error_cases() {
    let cases = [
        ("no output", "", "could not sign the commit"),
        ("indented line", "error: x\n  y", "could not sign the commit: error: x\n  y"),
        ("leading colon", ": z", "could not sign the commit: : z"),
        ("one line", "error: no key\n", "could not sign the commit: error: no key\n"),
        ("two lines", "a\nb\n", "could not sign the commit: a\nb\n"),
        ("spaces kept", "  padded  ", "could not sign the commit:   padded  "),
    ];
    for (name, output, stderr) in cases {
        let error = signing_failure_error(output);
        assert_eq!(error.signing_failed(), Some(SigningFailed { output: output.into() }), "{name}");
        assert_eq!(
            error,
            GitError { args: Vec::new(), code: None, stderr: stderr.into() },
            "{name}"
        );
    }
}
