# ADR 0174: a branch's join lock

- Date: 2026-12-25
- Decided by: Designer-Wuji while Bob was away, on Orc-Wuji #27244 (WO-cli-checkout review, cli hand-back FIX-FORWARD
  lines on checkout_lock.rs:5, checkout_lock.rs:1 and run_folder_remove.rs:71). It does not take Orc's
  recommendation on the lock name.

## What changed in the spec
- **SPEC-oplog "A branch's join lock".** `wuji_types::branch_lock_key(name)` maps a branch name without
  `refs/heads/` to a join lock key: each byte outside ASCII letters, digits, `-`, `_` and `.` becomes `_`, and the
  result is cut to 100 bytes. A name that already meets the zone rule is its own key.
- **SPEC-checkouts.** A checkout's `join-<parent>` and push's `join-<branch>` use that key. A branch moves only
  under its own join lock. So a verb that moves or deletes a checkout's own branch (save, save-push's save, absorb,
  undo, resolve, join, `folder remove`) holds the checkout's own branch lock as well as `join-<parent>`, taking the
  two in the byte order of their keys, and one lock once when the keys are equal. Remove's locks are stated:
  cli takes the join locks and `folders`, and folders' teardown takes the folder's lock.
- **SPEC-checkouts.** Every checkout line names a branch short, without `refs/heads/`.

## Why
- **Any parent.** `folder new` accepts any local branch as the parent, `feature/x` among them (SPEC-checkouts "A
  checkout"). The zone rule refuses `/`, so every verb in such a checkout refused. A key derived from the branch name
  alone serves every writer of that branch: sibling checkouts joining it, a child checkout's join, and `ccwuji push`.
- **Not the parent folder's id.** Orc recommended naming the lock from the parent folder's id. A parent often has no
  Wuji folder: `main` is checked out in the repository's main folder or nowhere, and a topic branch may be checked out
  nowhere. Sibling checkouts must still share one lock for their parent, so the key comes from the name.
- **Collisions are safe.** Two branches sharing a key only wait for each other. One branch never gets two keys, so no
  move goes unguarded. Case variants on a volume that ignores case share one lock file, as they share one ref. A hash
  would give case variants different keys, which is why the key is a byte map and not a hash.
- **The own-branch lock** (cli hand-back checkout_lock.rs:1). A child's join moves this checkout's branch under the
  child's `join-<parent>`, which is this branch's lock, while save held only this checkout's parent lock. A save could
  then commit files read before the child's move onto the moved tip. Holding the branch's own lock closes that race.
  Collisions rule out ordering by ancestry, so the two locks are taken in key order.
- **Remove.** folders' teardown already takes the folder's own lock under `folders` (SPEC-folders "The order"), so
  remove of a checkout is serialised as remove of a request folder is, with no lock of cli's own.

## Not chosen
- Refusing a parent whose name fails the zone rule at `folder new`. That would refuse the topic branches the scope
  names (creator #26310).
