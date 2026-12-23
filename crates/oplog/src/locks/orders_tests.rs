// codechi:test zut
use super::folding::Folding;
use super::orders::orders;
use oplog_memory::Memory;
use std::path::Path;
use wuji_api::LockFiles;

#[test]
fn orders_lists_this_locks_tickets() {
    let exact = "land.lock.wait-4-0123456789abcdef0123456789abcdef";
    let variant = "LAND.lock.wait-4-0123456789abcdef0123456789abcdef";
    let order = (4u64, 0x0123456789abcdef0123456789abcdefu128);
    for (names, folding, expected) in [
        (vec![exact], false, vec![order]),
        (vec!["land.lock.wait-4-0123456789ABCDEF0123456789ABCDEF"], false, vec![order]),
        (vec!["folders.lock.wait-4-0123456789abcdef0123456789abcdef", "land.lock",
              "land.lock.takeover", "land.lock.takeover.reap-7-1"], false, vec![]),
        (vec!["land.lock.wait-+4-0123456789abcdef0123456789abcdef"], false, vec![]),
        (vec!["land.lock.wait-4-+123456789abcdef0123456789abcdef"], false, vec![]),
        (vec![variant], false, vec![]),
        (vec![variant], true, vec![order]),
        (vec![exact, "LAND.lock.wait-5-0123456789abcdef0123456789abcdef"], false, vec![order]),
        (vec![exact, variant], false, vec![order]),
    ] {
        let m = Memory::new(Path::new("common"));
        for name in &names {
            m.set_lock_text(name, "");
        }
        let files: &dyn LockFiles = if folding { &Folding(&m) } else { &m };
        assert_eq!(orders(files, &m.path("land.lock")).unwrap(), expected, "{names:?} folding={folding}");
    }
}
