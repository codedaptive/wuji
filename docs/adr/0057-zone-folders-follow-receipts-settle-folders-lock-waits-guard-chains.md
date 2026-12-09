# 0057: zone folders follow their branch, receipts settle to onto, the folders lock waits, the guard chains

- Date: 2026-12-08
- Decided by: creator #11058 (required, every team now runs on ccwuji, Bob 12-08: release 0.9.3 ahead of
  everything else), from the teams' reports (tessera #27244, #27423, #27425, #27482, #27483; jin #27435; moot
  #27422; wuji #27386). The forms below are Designer-Wuji's, written while Bob is away.
- Spec changed:
  - SPEC-cli 06: zone folders follow their branch on every verb that moves it; a gone folder is skipped. SPEC-cli
    03 (join's fast-forward) and ACCEPT 03-kill point to it.
  - SPEC-cli 01: the config key `receipts` and `--receipts`. SPEC-join WO-join-1 "Receipts": a conflict on a
    receipt path settles to the onto side in every merge. SPEC-land 01 points to it.
  - SPEC-oplog WO-oplog-3: a held `folders` is waited for, up to 120 seconds.
  - SPEC-land 06 "Chained hooks" and SPEC-cli 06's guard rows: `guard install --chain`.

## Why
- **The zone folder lagged its branch.** join's fast-forward moved `zone/<z>` with the zone folder checked out on
  it, and only after-publish moved a zone folder. The folder then showed the join as staged reverts, which a zit
  could test under the tip's name (tessera #27482). after-publish's move already finds a folder wherever the
  branch has stood, so every zone-moving verb uses it. A refusal there never undoes the ref move: the request's
  join is done, and the folder is the zone coordinator's.
- **A vanished folder failed every zone** (tessera #27483). The spec already skipped a folder that is not present
  (WO-folders-8); a folder that goes while it is read is the same case. Dropping its registration is left to
  sweep, which tells gone from unreachable on evidence (ADR 0046); after-publish does not.
- **Receipts conflicted on every move** (tessera #27425, jin #27435, wuji #27386). ccjin renames hash-named receipt
  files, and git's rename detection pairs unrelated ones into rename/rename conflicts, even where the bytes match
  origin. git cannot turn rename detection off for some paths only, so the conflict is settled instead, to the
  side the work moves onto; the receipt is proven again after the move. Which paths are receipts is the
  repository's to say, so it is a config list with no default: Wuji does not know ccjin's folders.
- **The folders lock refused at once** (tessera #27244, #27423), so cuts, widens, refreshes and zits across zones
  lost a wake each. Folder makes are short; a bounded wait serializes them. 120 seconds is creator's figure.
- **The guard refused a repository with its own hooks** (moot #27422: a relative core.hooksPath `.githooks`).
  Wuji writes no git config (ccvcslib has no question for it), so setup points core.hooksPath at a shared folder
  and install chains to the old one. guard-hook runs the repository's hook after allowing, so the repository's
  rules still hold under the guard.
- **Not taken:** creator's side note on `show` failing for a published change. That text is codeteam-land's
  (land_v55/unknown_revision.py), not Wuji's; Wuji has no `show` verb.
