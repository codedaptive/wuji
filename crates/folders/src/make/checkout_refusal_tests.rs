// codechi:test zut
use std::path::Path;

use wuji_types::FolderError;

use super::checkout_refusal;

#[test]
fn checkout_refusal_is_not_a_folder_naming_a_checkout() {
    let FolderError::NotAFolder { path, reason } = checkout_refusal(Path::new("work/topic")) else {
        panic!("expected NotAFolder for a checkout");
    };
    assert_eq!(path, Path::new("work/topic"));
    assert_eq!(reason, "a Wuji checkout, which has no zone, request or attempt");
}
