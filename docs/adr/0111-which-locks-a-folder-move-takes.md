# 0111: which locks a folder move takes, and where cli names folder-<id>

- Date: 2026-12-18
- Decided by: Designer-Wuji, the spec put to the code as built, for Kong's tpqmzvvq#2 and #4 (Orc #16002).
- Spec changed: SPEC-folders WO-folders-1 "Two locks"; SPEC-cli 05's lock line.

## Why
- **A move's locks were stated three ways.** SPEC-folders put every branch op under `folders`, yet said a move
  takes the folder's lock alone, and said a folder-lock holder waits for nothing else. The code
  (move_folder_with_receipts) takes the folder's lock from its caller and, with the branch at `old`, applies its
  op through apply_protected_with_step, which takes `oplog`. It never takes `folders`.
- **The text now says so.** `folders` covers the branch op of every verb but a move; a move takes the folder's lock
  and its op's `oplog`; a folder-lock holder may wait on `oplog`, which every op takes last and whose holder waits
  on nothing, so no cycle forms.
- **cli names the fourth lock.** SPEC-cli 01 already named `folder-<id>`; SPEC-cli 05 now says which verbs take it.
