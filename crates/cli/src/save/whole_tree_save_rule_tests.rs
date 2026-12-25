// codechi:test zut
use std::path::PathBuf;

use wuji_types::SaveRule;

use super::{whole_tree_save_rule, DEFAULT_SAVE_REFUSE};

#[test]
fn a_checkout_save_keeps_the_refuse_list_and_has_no_outside_check() {
    let configured = vec!["**/*.txt".to_string()];
    let named = vec![PathBuf::from("src/a.rs")];
    let defaults: Vec<String> = DEFAULT_SAVE_REFUSE.iter().map(ToString::to_string).collect();
    let rows = [("unset", None, defaults), ("configured", Some(configured.as_slice()), configured.clone())];
    for (name, save_refuse, refuse) in rows {
        assert_eq!(
            whole_tree_save_rule(save_refuse, &named),
            SaveRule { allowed: Vec::new(), named: named.clone(), refuse },
            "{name}"
        );
    }
}
