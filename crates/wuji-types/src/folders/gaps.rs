use super::FolderRecord;

pub fn gaps(record: &FolderRecord) -> Vec<String> {
    record
        .needed_paths
        .iter()
        .filter(|needed| !record.work_order_paths.contains(needed))
        .cloned()
        .collect()
}
