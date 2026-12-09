# 0064: each merge settles receipts to its own ours side

- Date: 2026-12-08
- Decided by: Designer-Wuji while Bob is away, on Coord-join #11260 (receipts as built, ADR 0057).
- Spec changed: SPEC-join WO-join-1 "Receipts": which side a chained merge settles to; the settle as built; a
  settle git refuses.

## Why
- **"The onto side is the zone tip" read two ways.** It names where the work goes. A run of merges chains: replay
  merges each commit onto the running tip, and the partner merge merges each partner onto the merge so far. Read
  literally, every merge in the run would settle to the zone tip itself. Coord-join's replay settles to the running
  tip, and its partner merge to the merge so far; it read the spec as asking the zone tip for the partner merge and
  meant to change that.
- **Its own ours side, everywhere.** Settling to the zone tip mid-run would throw away a receipt change an earlier
  merge in the same run took clean, which the spec says is never touched. The replay and the partner merge then
  answer alike: each conflict goes to the side that merge is made onto. The first merge of a run is made onto the
  zone tip, so a run with one merge is unchanged.
- **A refused settle leaves the conflict, and remembering may answer it.** When onto holds a folder at a matched
  path, git refuses the settled tree; nothing settles, and the paths stay conflicted for a person. A remembered
  resolution is a person's own earlier answer to that conflict, so keeping receipt paths out of the store would
  only make them answer it again. The case needs a folder at a receipt path.
