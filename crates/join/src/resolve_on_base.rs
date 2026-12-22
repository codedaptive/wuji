use crate::receipts::Receipts;
use crate::resolve_on_base_settling::resolve_on_base_settling;
use crate::{JoinAnswer, JoinRunError, RequestBase};
use gitio::{Git, Oid};
use std::path::Path;

/// resolve_on_base_settling with no receipts: nothing settles, so the answer is the resolve alone.
pub(crate) fn resolve_on_base(
    git: &Git,
    folder: &Path,
    tree: &Oid,
    actor: &str,
) -> Result<(JoinAnswer, Option<RequestBase>), JoinRunError> {
    resolve_on_base_settling(git, folder, tree, actor, &Receipts(&|_: &Path| false)).map(|settled| settled.answer)
}
