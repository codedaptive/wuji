# 0079: a zone after-publish leaves in place pauses in its zone folder, and resolve settles it there

- Date: 2026-12-09
- Decided by: Bob, 2026-12-09, taking Designer-Wuji's recommendation (a), relayed by creator: after-publish pauses
  the zone's replay in its zone folder, `ccwuji resolve` settles it there, and joins into a paused zone are refused
  meanwhile. Written by Designer-Wuji, who settled the details below. land builds the pause, the twins and the
  zone resolve; join builds the continued mapped replay; cli builds the verbs' lines and refusals.
- Spec changed: SPEC-land 05 (a zone left in place pauses in its zone folder; its ZIT); SPEC-join WO-join-1 (the
  continued mapped replay), WO-join-5 (the store's readers); SPEC-cli 02 (status), 03 (join refused into a paused
  zone; resolve in a zone folder), 06 (after-publish and after-hotfix, verbs refused while a zone is paused).

## Why
- **A zone left in place had no way back.** When after-publish replays a zone onto the new origin and a commit
  conflicts, the zone is not moved and is listed with its files. Nothing led on from there. resolve was a
  request-folder verb, land's replays read no remembered resolutions, and the zone's next squash conflicted with
  origin too. The zone stayed on the old origin, and cli's next named a step no verb had.
- **The zone folder is where a coordinator resolves.** The pause reuses what a request's resolve already does: the
  markers, the refusal while one remains, the resolved tree taken from the caller, and the continued replay, with
  its state saved before the op so a repeat finishes once. The zone branch only ever moves forward, onto a
  published origin. Open requests keep their bases and rebase at their next join, as after any zone move.
- **Joins wait, so the pause never goes stale.** While paused, the zone stays at the tip its replay read. Every verb
  that would move it refuses, under the `join-<z>` that after-publish and resolve also hold. The final op still
  checks the tip and refuses a moved zone, with the state kept.
- **Details the ruling left to the designer:**
  - The pause is its own file, `wuji-zone-replay.json`, not a kind of wuji-join.json, so a request's resolve and its
    state reader never meet it.
  - land answers the pause and cli writes it. land depends on no folders code, and cli writes it only after the
    folder move, into a zone folder standing at the zone's tip. A folder off the tip, on a partner merge, or none
    at all leaves the zone listed as before, and `--move` replays it again once the folder is ready.
  - A zone replay's resolve records no remembered resolutions. Land replays read none, and since ADR 0077 and 0078
    every recorded answer is named by an op an agent's undo can reach. A zone's op is outside that reach. The
    designer's outline had it record them, as a request's resolve does; this replaces that.
  - A paused zone is left out of later after-publish calls and listed. When resolved, it sits on the origin it
    paused on, and the next after-publish moves it on.
- **Not taken.** (b) A request cut on origin taking the zone's commits. It needs a zone move that is not forward,
  adds a new kind of request holding a zone's commits, and breaks every open request's base. Letting joins go on
  while paused and having the finished replay take the new commits too: the pause's tip would go stale under the
  resolve, for a wait the coordinator ends.
