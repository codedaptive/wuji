// codechi:test zut
use std::path::Path;

use super::ticket_path::ticket_path;

#[test]
fn ticket_suffix_preserves_the_lock_extension_and_pads_the_nonce() {
    assert_eq!(
        ticket_path(Path::new("folders.lock"), (12, 15)),
        Path::new("folders.lock.wait-12-0000000000000000000000000000000f")
    );
}
