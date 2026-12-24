# 0135: a resolve keeps the partners

- Date: 2026-12-23
- Decided by: Bob, through creator: "Bob approved preserving partners across conflict resolution. Resolve rebuilds the
  partner merge over the current zone tip and recorded partners, retaining the resolution. Unchanged inputs must
  join without repeating the conflict. Changed partner or zone inputs require remerge, never stale reuse." Designer-Wuji
  wrote the spec lines while Bob was away (RD-away), including the conflicting-merge case below.
- Spec changed:
  - SPEC-join WO-join-6: "A resolve keeps the partners" replaces the line that the unchanged case's resolve ends on
    {zone tip, no partners}.
  - SPEC-cli 03: a set member's resolve rewrites the record to the base resolve answers. `left_partners` remains only
    for a merge that conflicts.

## Why
- **The loop.** Join's trace of a set member found the following: in the unchanged case the pause keeps
  {zone tip, no partners}, and resolve answered that base. The harness names the set's partners on every join, so the
  next join remerged, met the same conflict, and resolved again, and the case after that dropped the partners once
  more. It never ended, and resolve had no refusal to stop it.
- **Bob's pick.** Resolve keeps the recorded partners by making their merge again over the zone tip as it stands, so
  the request leaves resolve on its set's merge with its resolved work. A join whose inputs have not changed then
  replays nothing that meets the conflict. A join whose zone or partner moved remerges on the new inputs: the
  merge resolve made is never reused once its inputs have changed.
- **A merge that conflicts.** The new merge of the zone tip and the partners can conflict, since the zone tip now
  holds the resolution. Bob's words do not cover this case. It is the designer's call, the form recommended to Bob
  before he ruled: the resolve stands, the request stays on the zone tip without the partners, and the answer says
  why. Its next named join then answers PartnersConflicted, exit 3, with nothing moved. That is a stop a person acts
  on, not a loop. Refusing the whole resolve instead would throw away the work the person had just resolved.
- **The mechanism is join's.** The spec gives the outcomes Bob named. How the resolved commits come to sit on the
  rebuilt merge is settled in join's preflight against them, as wave 4's interface details were (ADR 0132).
- **Proof.** Join's zone tests cover the unchanged case and the changed case. Bob asked for both cases to be
  verified with Dan's land as well, and the evidence reported. That run is the orchestrator's to arrange after the
  order lands.
- **Scheduled after wave 4**, as Bob said; join owns the code and cli the reporting.

## Not chosen
- **A record of the resolved merge keyed on its inputs** (zone tip and every partner tip), reused while they match.
  It is a second store beside WO-join-5's remembered resolutions (house rule 1), and Bob's rule asks for a remerge,
  not a reuse, when an input moves. Join withdrew it.
- **The caller recording the base resolve answers and naming no partners** (a change in Dan's land only). That
  leaves the request without its partners' content, which is the loss Bob ruled against.
