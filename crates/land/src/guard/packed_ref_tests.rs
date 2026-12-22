// codechi:test rit
//! packed_ref: every case as a row. Expected values come from packed_ref's contract (SPEC-land 06 "A pack of the
//! refs": `<oid> SP <refname>` lines, the `#` header and `^` peel lines skipped, no value when absent or unreadable).

use gitio::Oid;

use super::packed_ref::packed_ref;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";

/// Row name, packed-refs bytes, the ref asked for, the oid expected.
type Row<'a> = (&'a str, Option<&'a [u8]>, &'a str, Option<&'a str>);

#[test]
fn packed_ref_cases() {
    let header = format!("# pack-refs with: peeled fully-peeled sorted \n{A} refs/heads/main\n");
    let peeled = format!("{A} refs/tags/v1\n^{B}\n{C} refs/heads/next\n");
    let prefix = format!("{A} refs/heads/main2\n{B} refs/heads/main\n");
    let other = format!("{A} refs/heads/other\n");
    let rows: [Row; 8] = [
        ("header then the ref", Some(header.as_bytes()), "refs/heads/main", Some(A)),
        ("ref after a peel line", Some(peeled.as_bytes()), "refs/heads/next", Some(C)),
        ("peeled tag gives its own oid", Some(peeled.as_bytes()), "refs/tags/v1", Some(A)),
        ("absent file", None, "refs/heads/main", None),
        ("file without the ref", Some(other.as_bytes()), "refs/heads/main", None),
        ("prefix name is not a match", Some(prefix.as_bytes()), "refs/heads/main", Some(B)),
        ("not UTF-8", Some(b"\xff\xfe refs/heads/main\n"), "refs/heads/main", None),
        ("empty file", Some(b""), "refs/heads/main", None),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, file, refname, want)| {
            let got = packed_ref(file, refname);
            let want = want.map(|text| Oid::parse(text).unwrap());
            (got != want).then(|| format!("{name}: got {got:?}, expected {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
