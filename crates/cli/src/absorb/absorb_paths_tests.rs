// codechi:test rit
use std::path::PathBuf;

use ::join::Left;
use snapshot::{RefusedPath, SavedChange, SavedPath};

use super::absorb_paths;

fn saved(path: &str, change: SavedChange) -> SavedPath {
    SavedPath { path: PathBuf::from(path), change }
}

fn refused(path: &str, why: &str) -> RefusedPath {
    RefusedPath { path: PathBuf::from(path), why: why.to_string() }
}

fn whole(path: &str, why: &str) -> Left {
    Left { path: path.to_string(), start: None, count: None, why: why.to_string() }
}

/// A row's name, its saved and refused inputs, then the expected paths to fold and paths left.
type Row = (&'static str, Vec<SavedPath>, Vec<RefusedPath>, Vec<&'static str>, Vec<Left>);

#[test]
fn absorb_paths_folds_what_the_rule_passes_and_leaves_what_it_refuses() {
    let changed = vec![
        saved("src/a", SavedChange::Modified),
        saved("src/b", SavedChange::Added),
        saved("src/c", SavedChange::Deleted),
        saved("src/x.pem", SavedChange::Added),
        saved("top", SavedChange::Modified),
    ];
    let rows: Vec<Row> = vec![
        ("nothing changed", vec![], vec![], vec![], vec![]),
        ("nothing refused", changed.clone(), vec![], vec!["src/a", "src/b", "src/c", "src/x.pem", "top"], vec![]),
        (
            "two refused, in the rule's order",
            changed.clone(),
            vec![refused("src/x.pem", "matches *.pem"), refused("top", "outside the request's paths")],
            vec!["src/a", "src/b", "src/c"],
            vec![whole("src/x.pem", "matches *.pem"), whole("top", "outside the request's paths")],
        ),
        (
            "everything refused",
            vec![saved("top", SavedChange::Modified)],
            vec![refused("top", "outside the request's paths")],
            vec![],
            vec![whole("top", "outside the request's paths")],
        ),
    ];
    for (name, saved, refused, fold, left) in rows {
        let fold: Vec<String> = fold.into_iter().map(str::to_string).collect();
        assert_eq!(absorb_paths(&saved, &refused), (fold, left), "{name}");
    }
}
