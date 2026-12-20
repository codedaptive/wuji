use crate::GitObjects;
use wuji_types::Oid;

pub fn object_bytes_absent_is_an_error<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let missing = Oid::parse(&"1".repeat(40)).unwrap();
    assert!(g.object_bytes(&[missing]).is_err());
}
