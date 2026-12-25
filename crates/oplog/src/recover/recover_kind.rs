use super::{intents_of_kind, recover_fold};
use wuji_api::OplogStore;
use wuji_types::{OpRecord, RecoverStopped};

pub(crate) fn recover_kind<G: ?Sized + wuji_api::GitRefs>(git: &G, store: OplogStore<'_>, kind: &str) -> Result<Vec<OpRecord>, RecoverStopped> {
    recover_fold(git, store, &format!("recover-{kind}"), |intents| intents_of_kind(intents, kind))
}
