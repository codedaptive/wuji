// codechi:test zut
use std::collections::BTreeMap;

use super::ref_moves::ref_moves;

type Refs = &'static [(&'static str, &'static str)];

fn map(refs: Refs) -> BTreeMap<String, String> {
    refs.iter().map(|(name, id)| (name.to_string(), id.to_string())).collect()
}

#[test]
fn every_ref_that_differs_is_listed_in_order() {
    let rows: [(&str, Refs, Refs, &[&str]); 5] = [
        ("no change", &[("refs/heads/main", "1")], &[("refs/heads/main", "1")], &[]),
        ("moved", &[("refs/heads/main", "1")], &[("refs/heads/main", "2")], &["refs/heads/main"]),
        ("added", &[], &[("refs/heads/work-a", "1")], &["refs/heads/work-a"]),
        ("removed", &[("refs/heads/work-a", "1")], &[], &["refs/heads/work-a"]),
        (
            "added, moved and removed beside one kept",
            &[("refs/heads/b", "1"), ("refs/heads/c", "1"), ("refs/heads/kept", "1")],
            &[("refs/heads/a", "1"), ("refs/heads/b", "2"), ("refs/heads/kept", "1")],
            &["refs/heads/a", "refs/heads/b", "refs/heads/c"],
        ),
    ];
    for (row, before, after, moves) in rows {
        assert_eq!(ref_moves(&map(before), &map(after)), moves, "row {row}");
    }
}
