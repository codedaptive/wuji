# ADR 0163: contracts C1 and C2 as the lanes settled them

- Date: 2026-12-25
- Decided by: Designer-Wuji while Bob was away, on the lanes' gaps: Coord-gitio #26615, Orc-Wuji #26570, Coord-land
  #26586, under ADR 0158 and ADR 0160.

## What changed in the spec
- **SPEC-checkouts, the record.** A checkout's record is its own type, CheckoutRecord in wuji-types, read by
  FoldersOps::read_checkout_record. read_folder_record answers None for a checkout's git dir. Folders' listing of
  every Wuji folder and cli's folder context read both, so uninit, disk, sweep and the parent's follow see
  checkouts. A missing parent is FolderError::ParentMissing.
- **SPEC-checkouts, Orc's choices.** A checkout has no build-output share in C1. need appends to the one `paths` list
  and takes `.`. cli checks the branch name before folders runs. WO-gitio-checkout-types comes before
  WO-folders-checkout, since the types live in wuji-types and wuji-api.
- **SPEC-land 06 and SPEC-api.** guard_decide holds the evidence-record rule (create only, under an intent; never
  moved or deleted), so guard_decide_with_packs applies it on both hooks once decide_with_evidence goes. There is a
  new ZUT row for it.

## Why
- Adding `checkout` to the zone, request and attempt record decoder would make every one of its 67 callers meet a
  kind it has no answer for. A separate record type keeps those callers as they are. Only the listings that must
  cover every folder change, so uninit still removes everything Wuji made.
- ADR 0160 kept evidence records write-once but named no function to hold the rule once decide_with_evidence went.

## Not changed
A raw `git push` to the guarded remote's origin or integration branch is still refused by the pre-push intent rule
(SPEC-land 06); ADR 0160 took away only the evidence check on Wuji's own ops (Orc-Wuji #26604, Kong on lqswvqpm).
