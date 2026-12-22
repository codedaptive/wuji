// codechi:test zut
use crate::sha1::sha1;

#[test]
fn published_vectors() {
    for (input, digest) in [
        ("", "da39a3ee5e6b4b0d3255bfef95601890afd80709"),
        ("abc", "a9993e364706816aba3e25717850c26c9cd0d89d"),
    ] {
        assert_eq!(sha1(input.as_bytes().to_vec()), digest, "{input:?}");
    }
}
