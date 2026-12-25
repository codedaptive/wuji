pub(crate) fn guarded_push(remote: &str, url: &str, push_urls: Option<&[String]>, guarded: &str) -> Option<bool> {
    if remote == guarded {
        return Some(true);
    }
    push_urls.map(|urls| urls.iter().any(|u| u == url))
}
