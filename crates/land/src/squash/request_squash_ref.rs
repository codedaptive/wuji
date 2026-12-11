pub(crate) fn request_squash_ref(zone: &str, request: &str) -> String {
    format!("refs/wuji/request-squash/{zone}/{request}")
}
