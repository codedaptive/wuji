// codechi:test zut
use super::folding::Folding;
use super::same_lock_file::same_lock_file;
use oplog_memory::Memory;
use std::path::Path;

#[test]
fn same_lock_file_lets_the_disk_decide() {
    for (row, on_disk, listed, folding, file, spelled, expected) in [
        ("identical names with nothing on disk", &[][..], &[][..], false, "land.lock", "land.lock", true),
        (
            "different names not equal ignoring case",
            &["land.lock", "folders.lock"][..],
            &["land.lock", "folders.lock"][..],
            true,
            "land.lock",
            "folders.lock",
            false,
        ),
        (
            "case variant whose exact spelling is listed, case-keeping disk",
            &["LAND.lock", "land.lock"][..],
            &["LAND.lock", "land.lock"][..],
            false,
            "LAND.lock",
            "land.lock",
            false,
        ),
        (
            "case variant whose exact spelling is listed, folding disk",
            &["LAND.lock", "land.lock"][..],
            &["LAND.lock", "land.lock"][..],
            true,
            "LAND.lock",
            "land.lock",
            false,
        ),
        (
            "case variant not listed, folding disk",
            &["LAND.lock"][..],
            &["LAND.lock"][..],
            true,
            "LAND.lock",
            "land.lock",
            true,
        ),
        (
            "case variant not listed, case-keeping disk",
            &["LAND.lock"][..],
            &["LAND.lock"][..],
            false,
            "LAND.lock",
            "land.lock",
            false,
        ),
    ] {
        let memory = Memory::new(Path::new("common"));
        for name in on_disk {
            memory.set_lock_text(name, "x");
        }
        let listed: Vec<String> = listed.iter().map(|name| (*name).to_owned()).collect();
        let got = if folding {
            same_lock_file(&Folding(&memory), &listed, file, spelled)
        } else {
            same_lock_file(&memory, &listed, file, spelled)
        };
        assert_eq!(got.expect(row), expected, "{row}");
    }
}
