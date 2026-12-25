use std::path::PathBuf;

use wuji_types::SaveRule;

use super::DEFAULT_SAVE_REFUSE;

pub(crate) fn whole_tree_save_rule(save_refuse: Option<&[String]>, named: &[PathBuf]) -> SaveRule {
    let refuse = match save_refuse {
        Some(list) => list.to_vec(),
        None => DEFAULT_SAVE_REFUSE.iter().map(|pattern| pattern.to_string()).collect(),
    };
    SaveRule { allowed: Vec::new(), named: named.to_vec(), refuse }
}
