// codechi:test zit
use crate::GitError;

fn error(args: &[&str], code: Option<i32>, stderr: &str) -> GitError {
    GitError { args: args.iter().map(|arg| arg.to_string()).collect(), code, stderr: stderr.into() }
}

#[test]
fn is_killed_by_signal_only_for_the_signal_tail_of_its_own_args() {
    let cases = [
        ("whole tail", error(&["write-tree"], None, "git write-tree was stopped by signal 9"), true),
        (
            "tail after message",
            error(
                &["-c", "core.hooksPath=/dev/null", "commit-tree", "abc"],
                None,
                "no exit code; git -c core.hooksPath=/dev/null commit-tree abc was stopped by signal 15",
            ),
            true,
        ),
        ("another git's args", error(&["write-tree"], None, "git read-tree was stopped by signal 9"), false),
        ("non-numeric signal", error(&["write-tree"], None, "git write-tree was stopped by signal KILL"), false),
        (
            "exit code present",
            error(&["write-tree"], Some(137), "git write-tree was stopped by signal 9"),
            false,
        ),
        ("empty args", error(&[], None, "git  was stopped by signal 9"), false),
        (
            "folder pair left out",
            error(&["-C", "/f", "write-tree"], None, "git write-tree was stopped by signal 9"),
            true,
        ),
        (
            "folder pair left out after message",
            error(&["-C", "/f", "write-tree"], None, "no exit code; git write-tree was stopped by signal 9"),
            true,
        ),
        ("folder pair alone", error(&["-C", "/f"], None, "git  was stopped by signal 9"), false),
        (
            "folder pair kept",
            error(&["-C", "/f", "write-tree"], None, "git -C /f write-tree was stopped by signal 9"),
            true,
        ),
    ];
    for (name, error, expected) in cases {
        assert_eq!(error.is_killed_by_signal(), expected, "{name}");
    }
}
