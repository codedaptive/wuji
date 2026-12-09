# 0060: join replays only the request's own commits

- Date: 2026-12-08
- Decided by: creator #11214 (tessera #27553), added to release 0.9.3, with Orc-Wuji's diagnosis and
  recommendation (#11215), which this takes with one addition. Written by Designer-Wuji while Bob is away.
- Spec changed: SPEC-join WO-join-2 "The replay range"; SPEC-cli 03 step 2 passes the record's base to every join.

## Why
- **A request cut before its zone's squash published replayed the squash's commits again.** after-publish moves
  `zone/<z>` onto the new origin by replaying the zone's later commits, so the old zone commits stop being
  ancestors of the zone tip. A plain join replayed merge_base(zone tip, request tip)..request tip, and that range
  then reached down past the request's own commits into the zone's. sync replayed 25, conflicted on most and
  left 12 empty commits on zone/sync; orc hit it too.
- **The record already knows where the request's own commits start.** The folder record's `base` is the zone
  commit the request sits on, rewritten on every rebase (SPEC-cli 03). Commits below it are the zone's: already in
  the zone, or folded into its published squash. Starting there needs no content comparison. Creator's patch-id
  idea could not match many commits folded into one squash.
- **The addition: the later of the two.** A fast-forward join leaves the record's base where it was while the zone
  takes the request's commits. Starting at the base alone would then replay commits the zone already holds. So the
  range starts at whichever of the base and merge_base is later. On a request's own line one is always the
  other's ancestor.
- A base that is not an ancestor of the request tip (a branch made by hand) falls back to merge_base, as before.
