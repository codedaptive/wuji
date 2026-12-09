# WO-land-5: after a publish

## after_publish(git, refs, published_zone, other_zones, actor) -> Result<Vec<ZoneMove>, AfterPublishError>
- The caller passes `other_zones`: the zones it wants moved now. A zone mid-test is left out by the caller and
  moved later with the same call (which zone is testing is not Wuji's to know).
- After a batch, the caller makes one call per published member zone, each naming that zone as
  the published zone. The other zones go in any one call's `other_zones`, and no member of the batch is ever
  among them (a published zone passed as a plain zone would replay its published commits again). Each member's
  squash is found on origin's first-parent line by its own trailers, so the order of the calls does not matter.
  No change to after_publish.
- The publishing zone: its tip == the published squash's Wuji-Squash-Of -> one op puts `zone/<zone>` on origin.
  It moved since (requests joined after the squash): join's replay_mapped(squash-of, tip, origin) and one op moves
  it there.
  Squash-of no longer in the zone (an earlier after_publish replayed the zone, as with an older reviewed squash): the
  source is its replayed counterpart, read from `refs/wuji/replayed/<zone>/<squash-of>`; the replay starts there.
- Replay records: every op that moves a zone by a replay writes
  `refs/wuji/replayed/<zone>/<old>` for each commit it replayed (from join's replay_mapped) and carries forward
  the records it holds; the record is read first and the source is not read when a record holds. The publishing
  zone's after_publish deletes, in its zone-move op, the published source's own record and every record of that
  zone whose value is at or behind the commit the zone holds for that source. When the zone holds neither the
  source nor its replay (Current for an older squash at or behind an already-published source: not moved), only
  the source's own record is deleted; records that cannot be ordered stay.
  folders' sweep_refs removes the family only for removed zones. On Current the deletes go in one records-only op
  (none when there is nothing to delete). A dropped commit is recorded as the tip before it; no zone is left in
  place for it.
- Older squash: the source is compared only with the zone's newest earlier squash; at or behind
  it: Current. A source not behind it, or one whose object is gone with no record held: SquashOfNotInZone, nothing
  moved (refuse, never guess).
- Every other zone: join's replay_mapped(merge_base(old origin, tip), tip, origin), `--attr-source=<origin>`; clean:
  one op moves the zone branch. Conflicted (any zone, the publishing one included): the zone is not moved, its
  records are neither written nor deleted, and it is listed with its files; its next publish deletes them. Every
  replay here is replay_mapped, commit by commit, and like every land replay it applies no remembered resolutions
  (SPEC-join WO-join-5).
- **Receipts** (ADR 0066). Every replay here, the publishing zone's included, takes the config's receipts (SPEC-join
  WO-join-1 "Receipts"): each replayed commit settles to the running tip, starting at origin (ADR 0064), and a
  zone whose conflicts all settle moves as a clean one. Each ZoneMove carries its own settled list (empty when none
  settled); a zone left in place is listed with the paths left conflicted only.
- These zone moves rewrite unproven commits only; nothing reachable from origin is touched.
- Each ZoneMove names the zone, old and new tip, and the open requests (from the caller's list) whose
  base is no longer the zone tip: they will rebase at their next join. Request folders are not moved here.
- The caller brings each named zone's folder to the zone branch's tip after this call, from the newest value the
  branch has held whose tree equals the folder's index (SPEC-cli 06). land takes no part in it.

## Tests
ZUT: which case a zone is in; the requests-to-rebase list. RIT (Nagatha): the other zone is replayed onto the new
origin; the publishing zone with and without later joins; a conflicting zone left in place and listed.
