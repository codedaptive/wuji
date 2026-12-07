//! teardown_values: each folder's path and presence, a gone one's evidence, numbered from 1 in the order given
//! (SPEC-folders WO-folders-8 "The teardown's order", step 1).

use std::path::PathBuf;

use super::{teardown_values, Teardown};
use crate::presence::GoneEvidence;

fn present(path: &str) -> Teardown {
    Teardown {
        path: PathBuf::from(path),
        admin_dir: PathBuf::from("/repo/.git/worktrees/r1"),
        gone: None,
    }
}

fn gone(path: &str) -> Teardown {
    Teardown {
        path: PathBuf::from(path),
        admin_dir: PathBuf::from("/repo/.git/worktrees/r2"),
        gone: Some(GoneEvidence {
            record_volume: 16777230,
            ancestor: PathBuf::from("/vol/zones"),
            ancestor_volume: 16777230,
        }),
    }
}

/// (case, the folders, the values expected in order)
type Row = (&'static str, Vec<Teardown>, Vec<(&'static str, &'static str)>);

#[test]
fn teardown_values_names_each_folder_in_order() {
    let rows: Vec<Row> = vec![
        ("no folders", vec![], vec![]),
        (
            "one present",
            vec![present("/vol/zones/r1")],
            vec![("folder.1", "/vol/zones/r1"), ("folder.1.presence", "present")],
        ),
        (
            "one gone",
            vec![gone("/vol/zones/r2")],
            vec![
                ("folder.1", "/vol/zones/r2"),
                ("folder.1.presence", "gone"),
                ("folder.1.record_volume", "16777230"),
                ("folder.1.ancestor", "/vol/zones"),
                ("folder.1.ancestor_volume", "16777230"),
            ],
        ),
        (
            "a present then a gone",
            vec![present("/vol/zones/r1"), gone("/vol/zones/r2")],
            vec![
                ("folder.1", "/vol/zones/r1"),
                ("folder.1.presence", "present"),
                ("folder.2", "/vol/zones/r2"),
                ("folder.2.presence", "gone"),
                ("folder.2.record_volume", "16777230"),
                ("folder.2.ancestor", "/vol/zones"),
                ("folder.2.ancestor_volume", "16777230"),
            ],
        ),
    ];
    for (name, folders, expected) in rows {
        let expected: Vec<(String, String)> =
            expected.into_iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        assert_eq!(teardown_values(&folders), expected, "{name}");
    }
}
