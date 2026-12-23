// codechi:test zut
use super::classify_lock_file::classify_lock_file;
use super::lock_file_kind::LockFileKind::*;

#[test]
fn classify_lock_file_names() {
    for (file, expected) in [
        ("join-a.lock.b.lock", Some(("join-a.lock.b.lock", Lock))),
        ("join-a.lock.b.lock.takeover", Some(("join-a.lock.b.lock", Takeover))),
        ("land.lock.takeover.reap-7-22", Some(("land.lock", Reap))),
        ("land.lock.wait-4-0123456789abcdef0123456789ABCDEF", Some(("land.lock", Ticket))),
        ("notes.txt", None),
        ("x.lock.bogus", None),
        ("x.lock.takeover.reap--2", None),
        ("x.lock.takeover.reap-1-", None),
        ("x.lock.takeover.reap-1-2-3", None),
        ("x.lock.wait-+2-0123456789abcdef0123456789abcdef", None),
        ("x.lock.wait-1-1234", None),
        ("x.lock.wait-2-0123456789abcdef0123456789abcdeg", None),
    ] {
        assert_eq!(classify_lock_file(file), expected.map(|(n, k)| (n.to_owned(), k)), "{file}");
    }
}
