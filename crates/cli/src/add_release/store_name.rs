use land::ReleaseStore;

pub(crate) fn store_name(store: &ReleaseStore) -> String {
    match store {
        ReleaseStore::Local => "local".to_string(),
        ReleaseStore::Remote(remote) => remote.clone(),
    }
}
