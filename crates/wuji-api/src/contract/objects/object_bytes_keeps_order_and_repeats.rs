use crate::GitObjects;

pub fn object_bytes_keeps_order_and_repeats<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let a = g.write_blob(b"a").unwrap();
    let b = g.write_blob(b"b").unwrap();
    assert_eq!(g.object_bytes(&[b.clone(), a, b]).unwrap(), [b"b", b"a", b"b"]);
}
