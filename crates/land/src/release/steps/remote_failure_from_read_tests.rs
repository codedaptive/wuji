use wuji_types::GitError;

use super::RemoteFailure;

fn error(code: i32, stderr: &str) -> GitError {
    GitError { args: vec!["ls-remote".to_string()], code: Some(code), stderr: stderr.to_string() }
}

#[test]
fn remote_failure_from_read_names_an_unreachable_remote_and_keeps_any_other_error() {
    let lost = "fatal: Could not read from remote repository.\n";
    let unreachable = RemoteFailure::Unreachable { remote: "backup".to_string() };
    let rows = [
        ("the remote cannot be read", error(128, lost), unreachable.clone()),
        ("the url cannot be accessed", error(128, "fatal: unable to access 'https://h/r': no host\n"), unreachable),
        ("another fatal error", error(128, "fatal: bad object\n"), RemoteFailure::Git(error(128, "fatal: bad object\n"))),
        ("the words under another code", error(1, lost), RemoteFailure::Git(error(1, lost))),
    ];
    for (name, given, want) in rows {
        assert_eq!(RemoteFailure::from_read("backup", given), want, "{name}");
    }
}
