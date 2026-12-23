use super::Fixture;
use wuji_api::GitRefs;
use wuji_types::Oid;

pub fn read_ref(f: &Fixture, refname: &str) -> Option<Oid> {
    f.git.read_ref(refname).unwrap()
}
