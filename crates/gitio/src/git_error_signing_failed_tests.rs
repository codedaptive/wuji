// codechi:test zit
use crate::signing_failure_error::signing_failure_error;
use crate::{GitError, SigningFailed};

#[test]
fn signing_failed_reads_stderr() {
    let some = |output: &str| Some(SigningFailed { output: output.into() });
    let text = |stderr: &str| GitError { args: Vec::new(), code: None, stderr: stderr.into() };
    let cases = [
        ("bare", text("could not sign the commit"), some("")),
        ("with output", text("could not sign the commit: no key"), some("no key")),
        ("multi-line output", text("could not sign the commit: a\nb\n"), some("a\nb\n")),
        ("prefix, empty rest", text("could not sign the commit: "), some("")),
        ("bare with a newline", text("could not sign the commit\n"), None),
        ("no space after the colon", text("could not sign the commit:x"), None),
        ("other text", text("git could not be run"), None),
        ("round trip, empty", signing_failure_error(""), some("")),
        ("round trip, text", signing_failure_error("error: x\n  y"), some("error: x\n  y")),
        ("round trip, colon text", signing_failure_error(": z"), some(": z")),
    ];
    for (name, error, expected) in cases {
        assert_eq!(error.signing_failed(), expected, "{name}");
    }
}
