# 0047: what codeteam's move from jj needs: request partners, a zone folder on its partners, release, widen

- Date: 2026-12-07
- Decided by: Bob, 2026-12-07, through creator. Wuji is finished when codeteam runs on it in place of jj, and
  each gap is built first in the queue. A gap is anything codeteam needs that ccwuji does not do yet; codeteam-jj's
  designer found them by mapping every jj call codeteam makes to a ccwuji verb. The map found four, all in
  codeteam's branch flow (its §3, folders as narrow as a request needs, and §17, sets). Written by Designer-Mortar
  while Bob is away; the forms below are the designer's.
- Spec changed:
  - SPEC-join WO-join-6: a partner is a zone or one open request of a zone, and the rule for reading a request
    partner's side; join_on_base_with, the join's partners named by the caller. WO-join-7: a request partner keeps
    its request in the recorded base.
  - SPEC-join WO-join-9 (new): release_partners.
  - SPEC-folders WO-folders-7: a request partner in the folder record.
  - SPEC-folders WO-folders-9 (new): a zone folder on its partners' merge for one run; widen and narrow.
  - SPEC-cli 05: `folder request --with <zone>/<request>`, `folder refresh --with`, and the new `folder release`,
    `folder widen` and `folder narrow`.
  - SPEC-cli 02: status's `partners` and `partner_moved` read request partners.
  - SPEC-cli 03: a set member's join reads request partners; `ccwuji join --with`. SPEC-cli 01: the agent-verb rule
    names it.
  - SPEC-cli 06: commit-files and after-publish meet a zone folder on a partner merge.
  - SPEC-cli 08: the folder row names the new subcommands.

The new calls sit beside the old ones, and every existing answer stays as it was. Two type fields are the exception:
join's `Partner.request` and folders' `RequestPartner.request` break every struct literal cli writes. So the squashes
that carry them land in one set with a cli rider that only adds `request: None` at each literal. The rest needs no
set, and the full cli work comes after.

## Why
- **A partner request.** In codeteam's sets, a partner's side is the last commit of the partner's open request
  folder, when there is one, and otherwise the partner zone's newest commit. That lets a member build against a
  partner's work before the partner joins. Wuji took partner zone tips only. `--with <zone>/<request>` names the
  request:
  - Its side is the branch tip, never the snapshot ref: committed work only, read without snapshotting the folder.
  - The side is the zone's tip instead when the request has joined or gone, so a member is never held to a stale
    commit.
  - The side is also the zone's tip when the request's tip holds this request's own commits. Two members of a set can
    each name the other's request, so a partner's request can sit on a merge that holds this request's earlier
    commits. Merging that side in would put those commits under the request, and the replay would drop them as
    already present, so they would never reach the zone. codeteam leaves such commits out of a partner's side for
    the same reason.
  - `ccwuji join --with` names the partners for one join. Without it, a member cut before its partner's request
    opened could only read that partner's zone. codeteam reads the partner's open request whenever there is one, so
    the harness names it at the join. join is an agent verb, but `--with` names partners, never the join's own
    folder, and who passes it is the harness's rule. Without `--with`, the record's partners are read again at each
    join.
  - Not chosen: naming a side by commit, since the harness would then carry a choice Wuji can make from the record.
- **The zone tests on a merge with the partners.** codeteam runs a set member's zone tests on a merge of the zone
  with each partner zone's newest commit, with the partners' paths in the checkout, and then puts the folder back.
  `folder refresh --with` does this. HEAD stays on the zone branch and only the index and files move, as every zone
  folder move already does, so nothing can move the zone onto partner content. commit-files is refused there for
  the same reason. The merge is recorded in the folder's record before the files move, so the plain refresh back
  finds where the folder stands even after a kill.
  - Not chosen: a detached HEAD at the merge. A commit made there would belong to no branch, and Wuji's zone folders
    stay on their branch.
- **Release.** When a set ends or drops a zone, codeteam takes each open request of that zone off its partner
  commits. The request goes onto the zone side of its merge, its unsaved edit with it, so its next join carries no
  partner work. Wuji rewrote a request's record to {zone tip, no partners} only inside a join or a resolve.
  - `folder release` replays the request's own commits onto the zone commit its merge was made on. Its unsaved work
    is saved first, as join saves it.
  - A conflict refuses with nothing moved. The request keeps its partners, and its join then takes only its own
    commits onto the zone.
  - Its op is a join-rebase, so a kill and an undo are handled as a plain join rebase's are, with no new detector.
- **Widen and narrow.** codeteam widens a folder for one check run and narrows it after: by the files a check
  covers, or for a zone, by its dependencies' paths. `need` is an agent's widening, and `ccwuji stats` counts it
  (ADR 0031). Counting the harness's run widenings would make that count say nothing about how well requests were
  cut. So `folder widen` records nothing, and `folder narrow` sets the cone back to what the record asks. save still
  refuses an edit to a widened path outside the request's paths.
- **Left for later.** In codeteam's sets, a member's pass stands when the partner commits that moved touch nothing in
  its scope. join_on_base asks for the unit tests again on any partner move. That is more runs than codeteam
  requires, never fewer, so it blocks nothing and is not taken here.
