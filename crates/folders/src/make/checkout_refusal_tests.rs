// codechi:test zut
use std::path::Path;

use wuji_types::FolderError;

use super::checkout_refusal;

#[test]
fn checkout_refusal_is_checkout_folder_naming_the_path() {
    let FolderError::CheckoutFolder { path } = checkout_refusal(Path::new("work/topic")) else {
        panic!("expected CheckoutFolder for a checkout");
    };
    assert_eq!(path, Path::new("work/topic"));
}
