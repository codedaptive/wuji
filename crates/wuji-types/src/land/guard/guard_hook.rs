#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuardHook {
    ReferenceTransaction { state: String },
    PrePush { remote: String, url: String, push_urls: Option<Vec<String>> },
}
