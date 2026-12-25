// codechi:test rit
use wuji_api::{GitObjects, GitRepo};
use crate::fixture::repo;
use crate::support::raw_opts;
use gitio::Git;
use testkit::{raw_git, RawGitOpts};
use wuji_types::Oid;

fn blob(git: &Git, bytes: &[u8]) -> Oid {
    let written = raw_git(&git.repo(), &["hash-object", "-w", "--stdin"], &RawGitOpts {
        stdin: Some(bytes.to_vec()), ..raw_opts()
    });
    Oid::parse(String::from_utf8(written.stdout).unwrap().trim_end()).unwrap()
}

#[test]
fn object_bytes_returns_stored_bytes() {
    let r = repo();
    let id = blob(&r.git, &[0xff, 0x00, 0xfe, b'\n', 0x80]);
    assert_eq!(r.git.object_bytes(&[id]).unwrap(), vec![vec![0xff, 0x00, 0xfe, b'\n', 0x80]]);
}
