// codechi:test zut
use wuji_types::Oid;

use super::{checkout_join_moves_parent, CheckoutJoinFacts};

fn oid(digit: char) -> Oid {
    Oid::parse(&digit.to_string().repeat(40)).unwrap()
}

#[test]
fn a_checkouts_join_moves_its_parent_only_forward_onto_work_of_its_own() {
    let rows = [
        ("a saved commit on the parent's tip", '1', '2', ['b', 'b', 'a'], true, true),
        ("unsaved work on the parent's tip", '1', '1', ['b', 'a', 'a'], true, true),
        ("no work at all", '1', '1', ['a', 'a', 'a'], true, false),
        ("the parent moved on", '3', '2', ['b', 'b', 'a'], false, false),
        ("saved commits that cancel out", '1', '2', ['a', 'a', 'a'], true, false),
        ("unsaved work that takes the saved commit back", '1', '2', ['a', 'b', 'a'], true, false),
    ];
    for (name, parent, branch, [folder_tree, branch_tree, base_tree], parent_in_branch, expected) in rows {
        let facts = CheckoutJoinFacts {
            parent_tip: oid(parent),
            branch_tip: oid(branch),
            base: oid('1'),
            folder_tree: oid(folder_tree),
            branch_tree: oid(branch_tree),
            base_tree: oid(base_tree),
            parent_in_branch,
        };
        assert_eq!(checkout_join_moves_parent(&facts), expected, "{name}");
    }
}
