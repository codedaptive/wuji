use crate::GitObjects;

pub fn write_blob_empty_reads_back_empty<G, K>(make: impl Fn() -> (G, K))
where
    G: GitObjects,
{
    let (g, _keep) = make();
    let bytes = b"";
    let id = g.write_blob(bytes).unwrap();
    assert_eq!(g.object_bytes(&[id]).unwrap(), [bytes.to_vec()]);
}
