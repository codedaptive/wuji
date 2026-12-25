use super::recover_fold;
use wuji_api::OplogStore;
use wuji_types::{OpRecord, RecoverStopped};

pub fn recover_in<G: ?Sized + wuji_api::GitRefs>(git: &G, store: OplogStore<'_>) -> Result<Vec<OpRecord>, RecoverStopped> {
    recover_fold(git, store, "recover", |intents| intents)
}
