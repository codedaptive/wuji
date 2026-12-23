// codechi:test zut
use crate::GitMemory;
use wuji_api::GitRefs;
use wuji_types::GitError;

#[test]
fn fail_once_after() {
    type Row<'a> = (&'a str, usize, &'a [(&'a str, bool)]);
    let rows: [Row<'_>; 2] = [
        ("skip 0 fails the next call then succeeds", 0,
            &[("rev_parse", false), ("read_ref", true), ("read_ref", false), ("rev_parse", false)]),
        ("skip 2 lets two calls through and fails the third", 2,
            &[("read_ref", false), ("rev_parse", false), ("read_ref", false), ("rev_parse", false),
                ("read_ref", true), ("read_ref", false), ("rev_parse", false)]),
    ];
    for (case, skip, calls) in rows {
        let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" });
        let error = GitError::refusal(vec!["read_ref".into()], "read failed");
        git.fail_once_after("read_ref", skip, error.clone());
        for (n, (method, fails)) in calls.iter().enumerate() {
            let got = match *method {
                "read_ref" => git.read_ref("refs/heads/main"),
                _ => git.rev_parse("HEAD"),
            };
            let expected = if *fails { Err(error.clone()) } else { Ok(None) };
            assert_eq!(got, expected, "{case}: call {n} {method}");
        }
    }
}
