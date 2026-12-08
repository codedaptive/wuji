//! turn_whole_refusal: a Plan refusal naming the folder.

use std::path::Path;

use super::turn_whole_refusal::turn_whole_refusal;
use super::FolderError;

#[test]
fn is_a_plan_refusal_naming_the_folder() {
    match turn_whole_refusal(Path::new("/work/zones/orc")) {
        FolderError::Plan(err) => {
            assert!(err.reason.contains("/work/zones/orc"), "{}", err.reason);
            assert!(err.reason.contains("sparse_off"), "{}", err.reason);
        }
        other => panic!("expected Plan, got {other:?}"),
    }
}
