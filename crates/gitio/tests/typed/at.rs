// codechi:test zit
use wuji_api::GitRepo;
use crate::fixture::repo;

#[test]
fn at() {
    let a = repo();
    let b = repo();
    let other = wuji_api::GitRepo::at(&a.git, &b.path);
    assert_eq!(other.repo(), b.path);
    assert_eq!(other.toplevel().unwrap().canonicalize().unwrap(), b.path.canonicalize().unwrap());
}
