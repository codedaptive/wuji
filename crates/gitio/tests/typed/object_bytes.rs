// codechi:test rit
use crate::fixture::repo;
use crate::support::raw_opts;
use gitio::{Git, Oid};
use testkit::{raw_git, RawGitOpts};

fn blob(git: &Git, bytes: &[u8]) -> Oid {
    let written = raw_git(&git.repo, &["hash-object", "-w", "--stdin"], &RawGitOpts {
        stdin: Some(bytes.to_vec()), ..raw_opts()
    });
    Oid::parse(String::from_utf8(written.stdout).unwrap().trim_end()).unwrap()
}

#[test]
fn object_bytes_returns_stored_bytes() {
    let r = repo();
    let bytes = [0xff, 0x00, 0xfe, b'\n', 0x80];
    let cases = [
        ("non_utf8", (blob(&r.git, &bytes), Some(bytes))),
        ("absent_carries_gits_stderr", (Oid::parse(&"1".repeat(40)).unwrap(), None)),
    ];
    crate::rows(cases, |(id, expected)| {
        let answer = r.git.object_bytes(&[id]);
        match expected {
            Some(bytes) => assert_eq!(answer.unwrap(), vec![bytes.to_vec()]),
            None => assert!(matches!(&answer, Err(error) if !error.stderr.is_empty())),
        }
    });
}
