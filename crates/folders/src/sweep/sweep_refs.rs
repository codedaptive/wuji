//! The ref sweep's deleted refnames alone, for callers that show no unreachable folders.
//! No unit test: it runs git; sweep_refs_named's header names the tests of the sweep.

use gitio::Git;
use oplog::ProtectedRef;

use super::sweep_refs_named;
use crate::make::FolderError;

/// sweep_refs_named's deleted refnames, with the same arguments, refusals and op. The folders it cannot reach are
/// left untouched and not returned: cli shows no unreachable folders until it calls sweep_refs_named.
pub fn sweep_refs(
    git: &Git,
    actor: &str,
    zones: &[String],
    extra_refs: &[String],
    protected: &[ProtectedRef],
) -> Result<Vec<String>, FolderError> {
    sweep_refs_named(git, actor, zones, extra_refs, protected).map(|swept| swept.deleted)
}
