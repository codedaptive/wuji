//! guard_install: put the guard's config and its two hooks in place, with no chain. It runs git and does file I/O,
//! so it has no sibling unit test. tests/land_rit/guard_installation.rs checks a fresh install's bytes of guard.json
//! and both hooks and, on unix, their exec bits, a repeat install changing nothing, ForeignHook refusing either hook
//! with nothing written and an install from a linked worktree. tests/land_rit/guard_codec.rs checks guard.json's
//! bytes. tests/guard_zit/install.rs checks old scripts replaced and a foreign hook beside an old script refused with
//! nothing written; tests/guard_zit/chain.rs checks guard.json with no chain.

use gitio::Git;

use super::guard_install_chained::guard_install_chained;
use super::GuardError;
use crate::LandRefs;

/// guard_install_chained with no chain: guard.json without a chain, and only the reference-transaction and pre-push
/// hooks. The caller must run check_hooks_path first: a relative core.hooksPath gets hooks only where git looks from
/// this worktree, leaving the other folders unguarded.
pub fn guard_install(git: &Git, refs: &LandRefs) -> Result<(), GuardError> {
    guard_install_chained(git, refs, None)
}
