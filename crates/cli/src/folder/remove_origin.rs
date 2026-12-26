use verbs::config::Config;
use wuji_types::ListedRecord;

pub(crate) fn remove_origin(record: &ListedRecord, config: &Config) -> Option<String> {
    match record {
        ListedRecord::Checkout(_) => None,
        ListedRecord::Folder(_) => config.origin_branch.as_ref().map(|branch| format!("refs/heads/{branch}")),
    }
}
