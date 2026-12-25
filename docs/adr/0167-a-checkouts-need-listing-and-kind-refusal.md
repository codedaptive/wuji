# ADR 0167: a checkout's need, its place in the folder listing, and its kind refusal

- Date: 2026-12-25
- Decided by: Orc-Wuji chose the three interface items (Orc #26737, on Coord-folders #26736). Designer-Wuji wrote
  them into the spec while Bob was away, keeping widen and narrow open to a checkout as ADR 0166 has them.

## What changed in the spec
- **SPEC-api, SPEC-checkouts.** FoldersOps gains `need_checkout_waiting(folder, paths, wait) -> Result<CheckoutRecord,
  FolderError>`. It appends the paths to the record's `paths` and answers the record. It writes no need line and
  records no gap. `Needed` and need_waiting stay a request folder's.
- **SPEC-api, SPEC-folders WO-folders-8, SPEC-checkouts.** wuji-types gains `ListedRecord { Folder(FolderRecord),
  Checkout(CheckoutRecord) }`. This is the type folders' listed_wuji_folders already built, moved to the interface
  crate. The `record` of FolderDisk and of SkippedFolder is a ListedRecord, so disk and sweep report checkouts.
- **SPEC-checkouts.** `FolderError::CheckoutFolder { path }` is the refusal by kind. A folders function that acts
  only on a zone, request or attempt folder returns it when given a checkout. cli's folder_kind_refusal reads it
  (exit 3, naming the kind). keep, drop, refresh, restart and release refuse a checkout this way.
- **SPEC-folders WO-folders-9, SPEC-cli 05.** widen_waiting and narrow_waiting take a checkout, and so do `folder
  widen` and `folder narrow`. A checkout's narrow sets the cone to its record's `paths`. In a checkout these verbs
  run under `join-<parent>`.

## Why
- A checkout is its own record type (ADR 0163). Needed carries a FolderRecord, so a checkout's need gets its own
  row, as read_checkout_record did, rather than Needed carrying either record.
- Before this change, disk could not report checkouts: FolderDisk and SkippedFolder held a FolderRecord, and ADR
  0163 asks disk to list them.
- A refusal is data. The kind refusal was NotAFolder with a reason string, which cli could only read by its text.
- Folders built its kind refusal into narrow and widen before ADR 0166 joined. SPEC-checkouts' "Upkeep in a
  checkout" says both take a checkout, and this change keeps that rule.

## Not chosen
- Needed carrying either record. Every request caller of need would have to match on a kind it never gets.
- Refusing widen and narrow in a checkout. Without them a checkout's cone could only grow through need, and
  nothing could reset it to the recorded paths.
