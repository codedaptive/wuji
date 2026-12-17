# 0104: an untracked receipt in a removal's way is taken out

- Date: 2026-12-12
- Decided by: Designer-Wuji while Bob is away, on gitio's proposal (#15312, WO-gitio-receipt-removed, a fix-forward
  for MOOT's team, Orc #15265), as ADR 0089's rule applied to a case it did not name.
- Spec changed: SPEC-gitio ("An untracked receipt in the way is overwritten": the removal candidate; step 2's "No
  candidate of any kind"; the questions table's folder_move_with_receipts row; the pin, v1.0.6, and its 1.0.x lines);
  SPEC-gitio-3 (the folder_move_with_receipts row and its ZIT); SPEC-folders (the `receipts` argument). Kong
  yupnuksq#1.

## Why
- **The case.** A folder move from `old` to `new` where `old` tracks a receipt, `new` does not, the index no longer
  holds it, and the folder holds an untracked file there. git's read-tree refuses: "Untracked working tree file ...
  would be removed by merge". ADR 0089's receipt candidate needs the path absent from `old`, so it did not apply,
  and the move stayed refused; deleting the file by hand let it through. MOOT's saves after a resolve met it.
- **The rule is ADR 0089's.** A receipt is its tool's output, rewritten after every move, so it is not work. A
  receipt in the way of a write is deleted and the move asked again; one in the way of a removal is the same file
  in the same place, and the move's own answer for the path is "absent". So it is deleted, and the path ends absent
  as `new` says. A path the receipts predicate does not match stays in the way, refused as before: Wuji never
  deletes an untracked file it cannot name as a receipt.
- **ccvcslib v1.0.6** answers that refusal as Refused (it was a failure), so gitio can read the paths and take the
  candidates out; the pin moves to it.
