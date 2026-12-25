use wuji_api::GitRefs;
use wuji_types::{CheckoutRecord, FolderError, Oid};

pub(crate) fn checkout_parent_tip<G: GitRefs + ?Sized>(git: &G, record: &CheckoutRecord) -> Result<Oid, FolderError> {
    git.read_ref(&record.parent)
        .map_err(FolderError::Git)?
        .ok_or_else(|| FolderError::ParentMissing { parent: record.parent.clone() })
}
