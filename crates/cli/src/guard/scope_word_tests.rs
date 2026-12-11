//! scope_word: each scope is git's own word for it.

use gitio::ConfigScope;

use super::scope_word;

#[test]
fn each_scope_is_gits_own_word() {
    let rows = [
        (ConfigScope::System, "system"),
        (ConfigScope::Global, "global"),
        (ConfigScope::Local, "local"),
        (ConfigScope::Worktree, "worktree"),
    ];
    for (scope, word) in rows {
        assert_eq!(scope_word(scope), word, "{scope:?}");
    }
}
