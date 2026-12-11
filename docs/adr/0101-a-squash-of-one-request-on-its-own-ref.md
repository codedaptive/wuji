# 0101: a squash of one request on its own ref

- Date: 2026-12-11
- Decided by: Bob, through creator: required, and an exception to the stop on new work, since it is part of the
  pipeline change he ordered and Dan's docs pipeline cannot land without it (asked by Dan's land lane). Written by
  Designer-Wuji while Bob is away; the forms below are the designer's.
- Spec changed: SPEC-land 13 (new): squash_request_with_commit_hooks, withdraw_request, is_request_squash,
  read_landing_requests. SPEC-land 00 its row; 01, 03, 04, 05, 08 and 12 their pointers. SPEC-cli 06: `ccwuji
  squash <zone> --only <request>`, `ccwuji withdraw <zone> --only <request>`, publish's next and the change-ID
  lookup. SPEC-cli 08: the notes.

## Why
- **The need.** codeteam's docs pipeline writes a zone's docs after its code squash publishes, in a request of its
  own. That docs request must land by itself while the zone's next code squash is out for review. Until now
  `ccwuji land` took only a zone squash, and a zone squash takes the zone's whole tip (or the parts of 0050), so
  the docs waited for the code or the code was reviewed again.
- **Its own ref, outside `refs/wuji/squash/`.** That folder holds one ref per zone, named by the zone alone, and
  git cannot hold `refs/wuji/squash/<zone>` and `refs/wuji/squash/<zone>/<request>` at once. A name such as
  `<zone>-<request>` in the same folder would be read as a zone by every reader that lists it. So the request's
  squash is `refs/wuji/request-squash/<zone>/<request>`, and the zone's ref, and the evidence on its commit, are
  never touched.
- **The request's work, replayed alone onto origin.** A request folder is cut from the zone's newest commit, which
  may hold unpublished work. The squash takes only the request's commits: those the zone holds with its
  Wuji-Request, then its own commits the zone does not hold yet, by join's replay range. Each is replayed onto
  origin, as squash_part replays (0050). Work that needs the zone's unpublished commits conflicts and is refused,
  naming the commit, rather than carrying zone work nobody reviewed with it.
- **The zone is not moved at squash time.** A move would rewrite the commit the zone's squash names as its source
  and stop its approval holding. The zone takes the request's published work at after-publish, as any other zone
  does: its replay drops the request's joined commits as emptied, and records each as the tip before it, so the
  zone's own squash still finds its source when it publishes.
- **One squash per zone per batch, of either kind.** A request squash and its zone's squash in one batch would
  publish one zone twice in one after-publish, once as the publishing zone and once as another. Keeping
  ZoneInBatch as it is costs at most one batch's wait, and the docs pipeline lands after its code squash anyway.
- **A trailer of its own.** `Wuji-Squash-Request` marks the commit, so read_squash still reads it as a squash
  (it keeps Wuji-Squash-Of), and the readers that find a zone's published squash on origin's line skip it. Without
  the skip, a published request squash would be read as its zone's newest squash, and the zone's next
  after-publish would refuse or misplace its source.
- **Withdraw too.** A request squash that is not wanted needs a way off its ref other than a publish.
- **Not chosen:**
  - Landing the request through publish-hotfix (0048): a hotfix skips the batch and its integration test, and its
    evidence is the hotfix rule's. The docs belong in the batch.
  - Moving the request to the zone's front, as `--without` reorders (0050): that rewrites the zone's squash
    source, and its approval would no longer hold.
  - Letting a request squash and its zone's squash share a batch: it needs after-publish to publish part of a zone,
    for a wait of one batch at most.
