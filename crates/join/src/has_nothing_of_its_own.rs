use wuji_types::Oid;

pub fn has_nothing_of_its_own(tip_tree: &Oid, base_tree: &Oid, has_commits_since_base: bool) -> bool {
    tip_tree == base_tree && has_commits_since_base
}
