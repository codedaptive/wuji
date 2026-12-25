use super::CheckoutJoinFacts;

pub(crate) fn checkout_join_moves_parent(facts: &CheckoutJoinFacts) -> bool {
    let unsaved = facts.folder_tree != facts.branch_tree;
    let nothing_of_its_own =
        ::join::has_nothing_of_its_own(&facts.folder_tree, &facts.base_tree, unsaved || facts.commits_since_base);
    facts.parent_in_branch && (unsaved || facts.branch_tip != facts.parent_tip) && !nothing_of_its_own
}
