// codechi:test zut
use super::folding::Folding;
use super::lock_file_kind::LockFileKind::{self, *};
use super::lock_member_kind::lock_member_kind;
use oplog_memory::Memory;
use std::path::Path;

#[test]
fn lock_member_kind_names_this_locks_files() {
    let land_ticket = "land.lock.wait-4-0123456789ABCDEF0123456789ABCDEF";
    let folders_ticket = "folders.lock.wait-4-0123456789abcdef0123456789abcdef";
    let land_ticket_lower = "land.lock.wait-4-0123456789abcdef0123456789abcdef";
    let signed_ticket = "land.lock.wait-+4-0123456789abcdef0123456789abcdef";
    for (row, on_disk, listed, folding, file, expected) in [
        ("the lock itself", &["land.lock"][..], &["land.lock"][..], false, "land.lock", Some(Lock)),
        (
            "its takeover guard",
            &["land.lock.takeover"][..],
            &["land.lock.takeover"][..],
            false,
            "land.lock.takeover",
            Some(Takeover),
        ),
        (
            "its reap guard",
            &["land.lock.takeover.reap-7-1"][..],
            &["land.lock.takeover.reap-7-1"][..],
            false,
            "land.lock.takeover.reap-7-1",
            Some(Reap),
        ),
        (
            "its ticket with an uppercase nonce",
            &[land_ticket][..],
            &[land_ticket][..],
            false,
            land_ticket,
            Some(Ticket),
        ),
        (
            "another lock's ticket",
            &[folders_ticket, land_ticket_lower][..],
            &[folders_ticket][..],
            true,
            folders_ticket,
            None,
        ),
        ("a name that is no lock file", &["notes.txt"][..], &["notes.txt"][..], false, "notes.txt", None),
        (
            "a ticket whose number carries a sign",
            &[signed_ticket][..],
            &[signed_ticket][..],
            false,
            signed_ticket,
            None,
        ),
        (
            "a case variant alone, folding disk",
            &["LAND.lock.takeover"][..],
            &["LAND.lock.takeover"][..],
            true,
            "LAND.lock.takeover",
            Some(Takeover),
        ),
    ] {
        let memory = Memory::new(Path::new("common"));
        for name in on_disk {
            memory.set_lock_text(name, "x");
        }
        let listed: Vec<String> = listed.iter().map(|name| (*name).to_owned()).collect();
        let got: Option<LockFileKind> = if folding {
            lock_member_kind(&Folding(&memory), &listed, file, "land.lock")
        } else {
            lock_member_kind(&memory, &listed, file, "land.lock")
        }
        .expect(row);
        assert_eq!(got, expected, "{row}");
    }
}
