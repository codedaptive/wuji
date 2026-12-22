// codechi:test zut
//! resolve_chain: an absolute chain stays as it is, a relative one goes under the worktree top.

use std::path::{Path, PathBuf};

use super::resolve_chain::resolve_chain;

#[test]
fn resolves_absolute_as_is_and_relative_under_top() {
    let cases = [
        ("/srv/hooks", "/work/repo", "/srv/hooks"),
        (".githooks", "/work/repo", "/work/repo/.githooks"),
        ("tools/hooks", "/work/repo", "/work/repo/tools/hooks"),
    ];
    for (chain, top, want) in cases {
        assert_eq!(resolve_chain(chain, Path::new(top)), PathBuf::from(want), "chain {chain:?}");
    }
}
