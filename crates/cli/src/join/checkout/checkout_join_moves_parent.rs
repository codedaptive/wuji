use super::CheckoutJoinFacts;

pub(crate) fn checkout_join_moves_parent(facts: &CheckoutJoinFacts) -> bool {
    let unsaved = facts.folder_tree != facts.branch_tree;
    let own_commits = unsaved || facts.branch_tip != facts.base;
    let nothing_of_its_own = own_commits && facts.folder_tree == facts.base_tree;
    facts.parent_in_branch && (unsaved || facts.branch_tip != facts.parent_tip) && !nothing_of_its_own
}
