// codechi:test zut
use wuji_types::Oid;

use super::{checkout_join_moves_parent, CheckoutJoinFacts};

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).unwrap()
}

#[test]
fn a_checkouts_join_moves_its_parent_only_forward_onto_work_of_its_own() {
    let rows = [
        ("a saved commit on the parent's tip", '1', '2', ['b', 'b', 'a'], true, true, true),
        ("unsaved work on the parent's tip", '1', '1', ['b', 'a', 'a'], true, false, true),
        ("no work at all", '1', '1', ['a', 'a', 'a'], true, false, false),
        ("the parent moved on", '3', '2', ['b', 'b', 'a'], false, true, false),
        ("saved commits that cancel out", '1', '2', ['a', 'a', 'a'], true, true, false),
        ("unsaved work that takes the saved commit back", '1', '2', ['a', 'b', 'a'], true, true, false),
        ("a branch behind its base holding the base's tree", '3', '2', ['a', 'a', 'a'], true, false, true),
        ("unsaved work reverting a saved commit on a branch behind its base", '3', '2', ['a', 'b', 'a'], true, false, false),
    ];
    for (name, parent, branch, [folder, saved, base], parent_in_branch, commits_since_base, expected) in rows {
        let facts = CheckoutJoinFacts {
            parent_tip: oid(parent),
            branch_tip: oid(branch),
            folder_tree: oid(folder),
            branch_tree: oid(saved),
            base_tree: oid(base),
            parent_in_branch,
            commits_since_base,
        };
        assert_eq!(checkout_join_moves_parent(&facts), expected, "{name}");
    }
}
