use std::path::PathBuf;

use wuji_types::{FolderRecord, SaveRule};

use super::whole_tree_save_rule;

pub fn save_rule_for(record: &FolderRecord, save_refuse: Option<&[String]>, named: &[PathBuf]) -> SaveRule {
    let allowed = if record.work_order_paths.iter().any(|path| path == ".") {
        Vec::new()
    } else {
        record.work_order_paths.iter().chain(&record.needed_paths).map(PathBuf::from).collect()
    };
    SaveRule { allowed, ..whole_tree_save_rule(save_refuse, named) }
}
