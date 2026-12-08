# 0050: a squash of part of a zone: a fix folded in, or a request held back

- Date: 2026-12-07
- Decided by: Bob, 2026-12-07, through creator: each gap in codeteam's move from jj is built first (ADR 0047), in
  the order Orc-Mortar sets (#9825: after the open answers for gaps 1-6). This is the seventh gap
  (Designer-CodeteamJJ, General, 20:17; Orc-Mortar #9822). Two places in codeteam's branch-flow spec squash less
  than the zone holds:
  - v5.5 §7 step 3: Kong's doc, comment and misfiled-test fixes are made in a folder of their own and folded into
    the squash that is out, keeping its change ID, so his approval holds and nothing is reviewed again. Work joined
    to the zone since the squash stays out, since Kong has not seen it and its zone tests may not have run. The fix
    still reaches the zone, so the next squash keeps it. Kong's transcripts hold 49 approvals with a fix out of
    2,167 (Designer-CodeteamJJ, General, 20:18), and the fold is needed whenever the zone has joined work since its
    squash.
  - v5.5 §19 step 2: a zone squashes its work less a request held back while it waits on another zone.

  `ccwuji squash <zone>` takes the zone's whole tip, and commit-files refuses request folders. Written by
  Designer-Mortar while Bob is away; the forms below are the designer's.
- Spec changed:
  - SPEC-land 12 (new): squash_part_with_commit_hooks, with `SquashPart::{Fix | Without}`. SPEC-land 00: its row.
    SPEC-land 01: a pointer to it.
  - SPEC-cli 06: `ccwuji squash <zone> --fix <request>` and `--without <request>...`. SPEC-cli 08: their notes.
  - SPEC-join WO-join-8: `replay_mapped_by_id`, replay_mapped with the tip given by id (added the same day, from
    land's preflight, Coord-land #9852 and Orc-Mortar #9853).

The new calls sit beside squash_with_commit_hooks and replay_mapped. SquashAnswer, SquashError and every existing
answer stay as they were, so nothing needs a set: join's call lands first, land's squash follows, and cli's flags
come after it.

## Why
- **The zone is put in order, then squashed as before.** after_publish takes a squash's Wuji-Squash-Of to mean that
  everything at or behind it was published, and replays only what lies above it (SPEC-land 05). So the squash's
  source must reach exactly what the squash carries. The call puts the commits it takes first on the zone and the
  rest above them, then squashes from the last commit taken, exactly as a whole squash does from the zone tip. The
  message, request lines, change ID, hooks, repeat check and after_publish then need no change. jj does the same:
  in §19 step 2 the kept-back commits are moved onto the squash, and a fold rebases the zone's later work onto the
  amended squash.
- **The zone's work never changes.** Only the order changes. The new tip must hold the old tip's tree, or nothing
  moves. So the zone's folder needs no move and no file changes. A request folder is replayed at its next join, as
  after any zone move. When nothing left out lies below what is taken (a held request that joined last, or a fix
  with nothing joined after the squash), the zone does not move at all.
- **A fix is named by its request.** A fix folder is a request folder of the zone, and it may save more than once.
  After its join, its commits carry its Wuji-Request, which is how a squash already names what it carries. The fix
  must have joined: that is how it reaches the zone, so the zone's next squash keeps it.
- **A second fix keeps the first.** After a fold, the squash's source is the fix's last commit, which sits just
  above what the squash carried before. The next fold takes everything at or behind that source, so it takes the
  first fix too.
- **A conflict refuses and names the request.** A later request that needs the held one conflicts when it is put
  below it. The answer names that commit's request, so the caller holds it back too, as §19 step 3 says.
- **No squash is remade under a landing.** A squash in the landing batch is refused, as withdraw refuses it, since
  the batch's publish moves the zone from that squash's own source.
- **Approval does not carry over.** Wuji binds each evidence record to one commit and its tree, and whether a review
  still holds is the caller's to decide (SPEC-land 00 and 10). codeteam's landing tool keeps Kong's approval when the
  squash differs from the reviewed commit by exactly his fix, and it decides that from the commits. Through Wuji it
  reads `ccwuji rereview` and records the approval for the new commit with `ccwuji evidence add`.
- **The zone's lock too.** The call can move the zone, so it takes `join-<zone>` after `land`. A join running
  meanwhile is told busy, never raced.
- **Replayed by id.** join's replay_mapped reads its tip as a full ref name, and gitio's read_ref refuses any name
  outside `refs/`. The commits a new order replays are named by no ref, so join adds replay_mapped_by_id, the same
  replay with the tip given by id. replay_mapped and its callers stay as they are.
- **Not chosen:**
  - A fix folded as the squash's tree plus the fix's change, with Wuji-Squash-Of left on the old source (Orc's first
    form). The squash's source would no longer say what it carries, so a second fix would drop the first.
  - A held request left out of the tree while Wuji-Squash-Of names the zone tip (Orc's second form). after_publish
    would take the held request as published and drop it from the zone.
  - Naming a fix by a commit: a fix folder can make several commits.
  - Carrying the evidence over inside Wuji: it would make Wuji judge a review.
  - A temporary ref for each replayed commit: a ref move outside the squash's one op.
  - replay_mapped changed to take an id: every caller that passes a ref name would change with it.
