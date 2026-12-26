# 0185: a narrow trait for the folder record

- Date: 2026-12-26
- Decided by: Orc-Wuji (#29253, #29256) on cli's preflight of WO-cli-gone-seam (#29245); built by gitio
  (WO-gitio-record-read-trait, #29255). Written by Designer-Wuji. Bob away (RD-away); for his review.
- Spec changed: SPEC-api (wuji-api wave 5: "FolderRecords: the folder record's four methods", the wave 5 suites,
  Tests).

## Why
- verbs' shared record helpers (read_base_of, read_request_base and the record rewrite) use four of FoldersOps' 37
  methods. Taking FoldersOps made their stand-in carry all 37, and nothing held it to the real record, so each
  caller's folder-gone row needed a real repository (cli nnwszmwp#1, ysmypulu#2 and #3).
- A trait of those four lets the helpers and their stand-in hold only what they use. House rule 3 puts a trait in
  the interface crate, so it lives in wuji-api beside FoldersOps, not in verbs (Orc #29253 amended cli's pick).
- A blanket impl over every FoldersOps means Folders and FoldersMemory change nothing, and FoldersOps keeps its
  methods, so no other caller moves.
- No contract case covered the four methods. House rule 6 wants one suite per interface, run on every
  implementation, the stand-ins included, so the new trait has its own suite and verbs' stand-in runs it.

## Not chosen
- The trait in verbs (cli's first pick): a trait lives in the interface crate, and folders' owners could not run
  its cases there.
- Taking the four methods out of FoldersOps: every other caller would move, for no gain the blanket impl does not
  already give.
- Making RequestRun generic over its git so each caller gets its own row (76 callers): a refactor candidate cli
  reports in its hand-back (house rule 8), not this order.
