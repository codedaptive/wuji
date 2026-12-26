# ADR 0176: remove reads no origin when none is given

- Date: 2026-12-25
- Decided by: Designer-Wuji while Bob was away, on Orc-Wuji #27604 (the folders lane's question, #27600). Recorded
  as an ADR on Orc #27633 (Kong's check, #27628).

## What changed in the spec
- **SPEC-folders WO-folders-5.** `remove_set_aside`'s `origin` is `Option<&str>`. None is read as an origin branch
  that does not exist: the origin is not read, and the zone alone decides whether the branch is joined. cli passes
  None for a checkout, and for a request folder whose config names no origin.
- **SPEC-folders WO-folders-5.** `ContentOn` lists its `Parent` arm beside `Zone` and `Origin` (ADR 0175 added it in
  SPEC-checkouts; this line had not caught up).

## Why
- A checkout's joined reading is its parent's and nothing else (ADR 0175). It has no origin to pass, and passing one
  would let origin content remove a checkout whose parent lacks its work.
- The config's origin became optional (ADR 0171). A request folder whose config names none has nothing to read, and
  SPEC-folders already says an origin branch that does not exist is not read: the zone alone decides (ADR 0112). None
  is that same case, so it refuses more removals, never fewer, and no work is lost.

## Not chosen
- A request folder's remove refusing bad-config when the config names no origin. Remove can decide safely from the
  zone alone, so refusing would block the cleanup for no protection.
- A separate checkout form of `remove_set_aside`. The teardown, the set-aside and the repeat record are the same;
  only the joined reading differs, and SPEC-checkouts gives that.
