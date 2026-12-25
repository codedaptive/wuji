use wuji_types::CheckoutRecord;

pub(crate) fn add_checkout_paths(record: &CheckoutRecord, paths: &[String]) -> (CheckoutRecord, Vec<String>) {
    let mut updated = record.clone();
    let mut added = Vec::new();
    for path in paths {
        if !updated.paths.contains(path) {
            updated.paths.push(path.clone());
            added.push(path.clone());
        }
    }
    (updated, added)
}
