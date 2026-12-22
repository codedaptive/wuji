# 0119: with_lock_notifying takes one LockRequest

- Date: 2026-12-22
- Decided by: Designer-Wuji, while Bob was away (RD-away), on Orc #17588 (Kong's B2 on oplog's half of the wz set).
- Spec changed: SPEC-oplog WO-oplog-3 (the lock waits).

## Why
- **The case.** `with_lock_notifying` took eight arguments. Since develop c12566a9, no crate function may allow
  clippy's `too_many_arguments`, so the signature had to change before the wz set lands.
- **The change.** The six values that name the lock and how to wait for it now travel as one value,
  `oplog::LockRequest {git, common, name, key, wait, pids}`, exported from oplog. The call is
  `with_lock_notifying(request, notify, work)`. `with_lock_waiting` and `with_lock` keep their own arguments, and
  what each does is unchanged. Nothing a user sees changes.
- **Not chosen.** Keeping the allow on this one function. c12566a9 removed every such allow from the crates, and
  an exception for one function would reopen what that change closed.
