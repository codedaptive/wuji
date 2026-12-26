// codechi:test zut

use std::io::ErrorKind;
use std::path::Path;

use system_memory::Memory;
use wuji_api::FileSystem;

use super::{gone_or_failed, BaseReadError};

#[test]
fn gone_or_failed_distinguishes_absence_from_a_failed_entry() {
    let folder = Path::new("/f");
    let rows = [
        ("absent", false, false, BaseReadError::Gone),
        ("present", true, false, BaseReadError::Failed("read failed".into())),
        ("entry error", false, true, BaseReadError::Failed("read failed".into())),
    ];
    for (name, present, entry_error, expected) in rows {
        let fs = Memory::new();
        if present {
            fs.create_dir_all(folder).unwrap();
        }
        if entry_error {
            fs.fail_entry_at(folder, ErrorKind::PermissionDenied);
        }
        assert_eq!(gone_or_failed(&fs, folder, "read failed".into()), expected, "{name}");
    }
}
