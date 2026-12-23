# 0123: wave 3 set B's interface moves

- Date: 2026-12-23
- Decided by: Designer-Wuji, while Bob was away (RD-away), on Orc-Wuji's picks (#18968, #19307, #19376) within the
  wave 3 plan (ADR 0122). Recorded on Kong's ask (via Coord-gitio #19387). On Bob's review list.
- Spec changed:
  - SPEC-api and SPEC-gitio: disk_usage_only moves from an inherent method on Git to GitObjects, taking
    `refs: &[String]`, with git-memory's answer and the contract cases where both sides answer alike (zone/orc
    489a85473).
  - SPEC-api and SPEC-gitio: realpath_forgiving's walk moves from gitio to wuji-types with a `canonicalize`
    argument. FileSystem gains `realpath_forgiving(path) -> PathBuf`, with a file_system contract case. gitio's
    public realpath_forgiving goes (zone/orc 404f3f067).
  - SPEC-api: lock_file_name, lock_name_is_queued and `lock_wait_bound(&LockName, wait) -> Option<Duration>` move
    from oplog to wuji-types as pure free functions. LogMemory holds each lock under its file name. It notifies only
    where lock_wait_bound gives a bound above zero (zone/orc 603b69252, and this change for the bound above zero).

## Why
- **folders reaches git through traits, bound per function (ADR 0122).** disk_usage_only was the one git call
  folders' disk made that no trait carried, so folders could not call it through `&G` and a stand-in. It reports
  the bytes of stored objects, so it goes in GitObjects. A generic method cannot sit in an object-safe trait, so it
  takes `refs: &[String]`, which its one caller already passes. git-memory cannot match git's compressed on-disk
  figure, so the contract suite compares the two sides only where both answer alike. Those cases are no refs, the
  two ref-name refusals, an unknown ref, and more than zero for a ref nothing else reaches.
- **folders and cli depend on no gitio for files.** They used gitio's public realpath_forgiving to match a gone
  folder to its worktree entry. That function reads the disk, so a converted folders cannot call it, and its
  stand-in could not follow links that exist only in system-memory's tree. The walk is pure once the canonicalize
  step is an argument. So it goes to wuji-types, the lowest crate that covers gitio and both file systems (house
  rule 1). gitio calls it with std's canonicalize. FileSystem offers it with its own canonicalize, so the logic's
  answer and the stand-in's tree agree. gitio's public form goes, with no copy left behind.
- **LogMemory needs the real lock rules.** It must refuse a bad zone or folder id exactly as oplog does. It must
  also call the notifier only where oplog would start a wait. Both are oplog's rules, so they move down to
  wuji-types where both reach them (house rule 1). This replaces ADR 0122's preflight pick that kept
  lock_name_is_queued in oplog. That pick was about an inherent impl on a foreign type, and free functions meet it.
  oplog keeps only its retry decision. The real store retries only while the time waited is below the bound
  (oplog's decide_lock_wait). A queued lock asked with a wait of zero is therefore refused at once without a
  notice, like Land and Rename. So the stand-in notifies only for a bound above zero (Coord-oplog #19384).

## Not chosen
- **disk_usage_only kept inherent, with folders taking a `&Git`.** That would tie folders' disk to the real git
  and leave its tests real-git tests, which wave 3 is there to end.
- **An exact-size contract for disk_usage_only.** git's figure depends on packing and compression, so no stand-in
  can match it.
- **FileSystem's realpath_forgiving written twice, once per implementation.** That is two copies of one walk.
- **LogMemory with its own copy of the lock rules,** or a stand-in that notifies on every held lock. Either would
  let the stand-in drift from oplog, which the log_ops suite is there to prevent.
