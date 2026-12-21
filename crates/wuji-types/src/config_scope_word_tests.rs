// codechi:test zut
use crate::ConfigScope;

#[test]
fn word_is_the_show_scope_name() {
    let rows = [
        (ConfigScope::System, "system"),
        (ConfigScope::Global, "global"),
        (ConfigScope::Local, "local"),
        (ConfigScope::Worktree, "worktree"),
    ];
    for (scope, expected) in rows {
        assert_eq!(scope.word(), expected, "{scope:?}");
    }
}
