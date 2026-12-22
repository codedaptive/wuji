# WO-land-13: a squash of one request on its own ref (ADR 0101)

One request's work squashed alone onto origin, under a ref of its own, so it can land and publish without the
zone's squash. The zone's branch, the zone's squash ref and that squash's evidence are left as they are. codeteam's
docs pipeline lands a docs-only request this way while the zone's code squash is out for review.

## squash_request_with_commit_hooks(git, refs, zone, request, request_ref, base, actor, message, receipts) -> Result<Settled<SquashRequestAnswer>, SquashRequestError>
- `request` is the request's name; `request_ref` its branch and `base` its folder record's base, both read by the
  caller from the record as join's caller reads them (SPEC-join WO-join-2, "The replay range"). `message` is
  squash's (01, "The caller's message"). `receipts` is the config's, as every land replay takes it (ADR 0066).
- **The ref** is `refs/wuji/request-squash/<zone>/<request>`. It sits outside `refs/wuji/squash/`, which holds
  one ref per zone named by the zone alone, so no reader of a zone's squash ever finds it.
- origin is the tip of `refs.origin_branch`; the zone tip is `refs/heads/zone/<zone>`.
- **The commits taken**, in this order:
  1. The zone's commits C1..Cn (rev_list(merge_base(origin, zone tip), zone tip), oldest first, as squash's
     request lines read them, 01) that carry `Wuji-Request: <request>`: what the request has joined.
  2. The request's own commits the zone does not hold: join's replay range (SPEC-join WO-join-2, ADR 0060, ADR 0117),
     from `join::replay_range_start_with_origin(git, zone tip, Some(origin), request tip, base)` to the tip of
     `request_ref`, oldest first, with origin the tip squash_bounds reads. The start is replay_range_start's, moved
     past the merge base of the request tip and origin when it lies at or below it, so a request moved onto a newer
     origin takes only its own commits. No start (request and zone unrelated): `Unrelated {origin: zone tip,
     source: request tip}`. Empty when the request has joined all it saved.
  - A merge commit among them is `MergeInRequest {commit}`, nothing moved: a merge cannot be replayed as one change.
  - None taken: `Nothing {source: origin}`, as squash answers a zone with nothing to squash (01), nothing moved.
- **The replay.** Each taken commit is replayed alone onto the one before, starting at origin, as squash_part's
  new order replays (12): join's replay_mapped_by_id from its parent to itself, by id, no ref made for it, an
  emptied commit dropped by WO-join-8's rule, its merge attributes read from the running tip it replays onto, as
  squash_part's replays read them (as built). Receipt conflicts settle to the running tip
  (SPEC-join WO-join-1 "Receipts", ADR 0064); the answer carries the paths settled.
  - A replay that conflicts is `ReplayConflicted {commit, files}`, nothing moved: the request needs work origin
    does not hold yet, so it lands with its zone's squash, or after it.
  - Every commit dropped as emptied: `Nothing {source: origin}`, nothing moved; origin already holds the request's
    work.
- **The squash commit**: the last replay's tree, parent origin, made through gitio commit_with_hooks as squash
  makes it (01, "Hooks"), with the same refusals (Refused, Unreadable).
  - Message: squash's message (01) with one request line, `- <request>: <subject>; <subject>` from the subjects
    of the commits taken, in order; or the caller's text, then that line.
  - Trailers: `Wuji-Change-Id`, `Wuji-Zone: <zone>`, `Wuji-Squash-Of: <the last taken commit, as read, not its
    replay>`, and `Wuji-Squash-Request: <request>`, last. read_squash reads it as any squash (01). The hooked
    message must read back with these four last values unchanged, else Unreadable, as squash's.
- **Change ID:** read from the commit at the ref when the ref exists and its commit is not an ancestor of origin;
  otherwise new_change_id(). So a request squashed again before it publishes keeps its change ID, and `ccwuji
  rereview` shows what changed (02).
- **One op**, kind `land-squash-request`, moves the ref to the new commit, with its expected old value. Same tree,
  parent and message as the commit already there: Same, no op, as squash's repeat (01). Nothing, ReplayConflicted,
  a refusing hook and every refusal write no op and move nothing.
- **Nothing else moves.** The zone branch, `refs/wuji/squash/<zone>`, the request's branch and every replay record
  stay as they were. No commit of the zone or the request is rewritten; the replayed commits are reached by
  nothing but the squash's tree.
- A request squash that is a member of the batch in the landing state is `Landing {commit, change_id}`, nothing
  moved, as withdraw refuses it (01).
- The caller holds `land`, then `join-<zone>`, as squash's caller does (SPEC-cli 06), and has run recover.
- `SquashRequestError::{Squash(HookedCommitSquashError) | State(LandingStateError) | Join(JoinError) |
  OpFailed(OpRecord) | OpRepeated(OpRecord)}`, as SquashPartError reads them (12). The refusals are answers
  beside SquashAnswer: `SquashRequestAnswer::{Squashed(SquashAnswer) | MergeInRequest {commit} | ReplayConflicted
  {commit, files} | Landing {commit, change_id}}`, with the settled paths beside it.

## withdraw_request(git, refs, zone, request, actor) -> Withdrawn {commit, change_id} | Absent
- withdraw (01) for the request squash's ref: one op deletes `refs/wuji/request-squash/<zone>/<request>`, with the
  same refusals (published; a member of the landing batch) and Absent with no ref.

## Who reads a request squash
- **A squash is a request squash** when it carries `Wuji-Squash-Request`. `is_request_squash(commit message)` is
  land's public read of it, beside read_squash.
- **land** (03): it lands as any squash. Its member in the landing state adds `"request":"<request>"` after
  `zone`, written only for a request squash, so every other state reads byte for byte as before. Its merge
  message is `land <change id> (<zone>/<request>)`. ZoneInBatch is unchanged: a batch holds at most one squash per
  zone, of either kind.
- **read_landing_requests(git) -> Result<Option<Vec<(String, String, String)>>, LandingStateError>**: each request
  member as its change ID's text, zone and request, in landing order (empty when none); None with no landing
  state. It reads as read_landing_batch does, with the same errors, and writes nothing. BatchMember keeps
  {change_id, zone}.
- **publish** (04): its clean-up deletes a request member's ref, `refs/wuji/request-squash/<zone>/<request>`,
  when it still holds that member's squash, by the same rule as a zone member's ref.
- **after_publish** (05): a request member publishes no zone. The caller names a request member's zone among the
  zones moved as every other zone is (05), or in after_hotfix's call (11) when no zone squash was published. That
  replay drops the request's joined commits as emptied (WO-join-8's rule), since origin now holds their work, and
  records each dropped commit as the tip before it (05, "Replay records"), so the zone's own squash still finds its
  source.
- **read_squash_of** (12, helpers) and every reader that takes a commit on origin's first-parent line (itself or as another parent of a merge
  there, 05) as a zone's
  published squash skip a commit that carries `Wuji-Squash-Request`. A published request squash is never a
  zone's newest earlier squash (05).
- **The request after the publish** joins as before: its own commits replay empty onto a zone that holds origin's
  work and are dropped (SPEC-join WO-join-2, by WO-join-1's empty-commit rule), and its folder is then removed as any joined request's.
- **Evidence** is the squash commit's, as for any squash (10): the rule's `land` list holds for it at land.

## Tests
- ZUT: the commits taken (joined only, unjoined only, both); the change-ID choice; the repeat decision; the
  landing state's request key encoded and decoded, and every other state unchanged; is_request_squash.
- ZIT (land zone): a request not joined is squashed alone onto origin while the zone has other work, and the zone,
  its squash ref and the request branch do not move; a joined request is squashed from the zone's commits that
  carry it; a request whose work needs unpublished zone work is ReplayConflicted, nothing moved; a repeat is Same;
  a squash again after a new save keeps the change ID; the squash lands, publishes and its ref is deleted; then
  after_publish with the zone among the others drops the request's joined commits, and the zone's own squash,
  made before, still lands and publishes, after_publish finding its source; a batch with the request squash and
  its zone's squash is ZoneInBatch; withdraw_request deletes the ref and refuses a landing member.
- RIT (Nagatha): through the binary, `ccwuji squash <zone> --only <request>`, `ccwuji land`, `ccwuji publish` and
  `ccwuji after-publish --move <zone>` land a docs-only request while the zone's squash stays approved and then
  lands on its own.
