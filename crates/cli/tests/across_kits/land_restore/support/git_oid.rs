use super::git_out;
use wuji_types::Oid;
use std::path::Path;

pub fn git_oid(repo: &Path, args: &[&str], stdin: Option<&[u8]>) -> Oid {
    Oid::parse(std::str::from_utf8(&git_out(repo, args, stdin)).unwrap().trim_end()).unwrap()
}
