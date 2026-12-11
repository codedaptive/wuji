# 0089: an untracked receipt in the way is overwritten

- Date: 2026-12-10
- Decided by: Designer-Wuji, on the orchestrator's recommendation, for a fix Bob marked required through creator,
  who then confirmed the plan. Bob is away; this ADR is on his next review.
- Spec changed: SPEC-gitio "An untracked receipt in the way is overwritten" and its question table row;
  SPEC-gitio-3's folder_move row and Tests; SPEC-folders WO-folders-4 (`receipts`); SPEC-cli 01 (`receipts`).

## Why
- **An agent was stuck.** Xiu's request folder was cut with paths that leave out `validation/jin`. ccjin still wrote
  its receipts there. When the zone's tracked receipts for that path moved in, `ccwuji save` exited 5: "Untracked
  working tree file validation/jin/... would be removed by merge". Every repeat failed the same way until the file
  was deleted by hand. The feature list promises no state an agent can get stuck in.
- **The spec made that refusal right until now.** folder_move refuses an untracked file in the way unless it holds
  `new`'s bytes (ADR 0067). A receipt never does: its tool writes a new one after every run.
- **A receipt is not work.** The config's `receipts` names files a tool rewrites and proves again after every move.
  Every merge Wuji makes already settles them to the side it moves onto (ADR 0057, ADR 0064). Overwriting an
  untracked one in a folder move is the same rule in the one place it was missing. Every other untracked file still
  refuses, so the rule against losing work stands.
- **Why not make every folder hold the receipts' paths.** That only shapes folders cut after it ships. The folders
  that fail today are already cut, and this fixes them too.
- **Delete, then move.** gitio deletes each matching file and lets git's move write `new`'s version, or leave it out
  where the folder's paths do not hold it. It needs no new ccvcslib question and works in a partial folder. A
  refusal on another path leaves the receipts deleted: their tool writes them again on its next run.
- **gitio knows no patterns.** The caller passes a predicate built from the config, as join's and folders' receipts
  matchers already are. cli passes it to every folder move. A repository with no `receipts` set sees no change.
- **When.** In 0.9.5, as a hotfix. Until it ships, deleting the one receipt file in the request folder and repeating
  the save unblocks it.
- **Corrected the same day, after review.**
  - move_folder's `receipts` is named as the argument after `index_tree`, not by a count.
  - Every folder move the spec writes out now passes the receipts: the resolve fallback (SPEC-folders), resolve's
    move (SPEC-cli 03), and the zone folders' move after a publish (SPEC-cli 06).
  - SPEC-gitio's step 2 refuses only when there is no candidate of either kind, as the receipts bullet needs.
  - SPEC-gitio-3's folder_move row says a refusal can leave a deleted receipt deleted.
  - The form without `receipts` stays only until every caller passes them, so each lane can land on its own.
- **Settled with gitio as it built the rule.** A receipt candidate is one `new` holds as a file or a link; a folder
  in `new` over an untracked receipt file still refuses, since the rule never asked Wuji to delete a file to make
  room for a folder. A link is deleted as a link. When the take-in itself is refused, the receipts are still
  deleted and the move goes on with the index as it was.
- **Names.** The forms with receipts get names of their own: gitio's `folder_move_with_receipts(folder, old, new,
  receipts)` and folders' `move_folder_with_receipts(git, folder, old, new, saved, actor, index_tree, receipts)`.
  The plain forms, `folder_move` and `move_folder`, are the receipts forms with a matcher that matches nothing, kept
  so every caller compiles while each lane moves its callers, and removed once no caller outside their crate is
  left. SPEC-folders
  WO-folders-4 and SPEC-gitio-3 name both. SPEC-cli 01's list of verbs that pass receipts now names undo as
  well, which its "every folder move a verb makes" already covered.
- **The plain folders form goes (2026-12-11).** cli now passes receipts on every folder move, so folders removes
  `move_folder`, and the spec names `move_folder_with_receipts` wherever a folder moves (SPEC-folders, SPEC-join,
  SPEC-land 03, SPEC-cli 02 to 06). A caller with no receipts passes a matcher that matches nothing. gitio's plain
  `folder_move` stays until nothing outside gitio calls it (SPEC-gitio-3).
- **The plain gitio form goes too (2026-12-11).** Nothing outside gitio called `folder_move` any more, so gitio
  removed it, and the spec names only `folder_move_with_receipts` (SPEC-gitio, SPEC-gitio-3, SPEC-join).
