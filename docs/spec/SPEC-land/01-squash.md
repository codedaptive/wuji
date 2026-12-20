# WO-land-1: squash and would-it-merge

## squash_with_commit_hooks(git, refs, zone, actor, message) -> Result<SquashAnswer, HookedCommitSquashError> (the hookless squash and squash_with_message removed; the names as built, ADR 0010)
- `HookedCommitSquashError::{Squash(SquashError) | Refused(HookedCommitRefusal) | Unreadable{part, message}}`.
- SquashAnswer: Made(Squash) | Same(Squash) | Nothing{source} | Conflicted{files}, where Squash is
  {commit, change_id, source, requests}. Made: a new commit; Same: the repeat below; the other two as below.
- origin = tip of `refs.origin_branch`; source = tip of `zone/<zone>`; base = merge_base(origin, source).
  source == base: nothing to squash, says so.
- tree = gitio merge_tree(`--merge-base=<base>`, origin, source), `--attr-source=<origin>` (commit checked first, as
  SPEC-join WO-join-1). Merge attributes are read as gitio reads them (SPEC-gitio WO-gitio-2, "Merge attributes"):
  origin's `.gitattributes` and the repository's `info/attributes` among them; so are would_merge's and every
  landing merge's. This moves the zone's changes, not its files: what landed meanwhile is kept.
  Conflicted: no commit, no ref; the files listed; next step: the zone joins a rebase (after-publish, WO-land-5).
  Receipt paths settle to origin's side first (SPEC-join WO-join-1 "Receipts", ADR 0057); so do would_merge's
  and every landing merge's, to the integration tip's side, and would_merge_with's at each step, to the result it
  merges onto, as successive lands would (ADR 0064). after_publish, after_hotfix and squash_part's reorder settle
  as 05, 11 and 12 say (ADR 0066).
- **The settling forms** (ADR 0066). Each land entry point that merges or replays has a form beside it, named
  `<name>_settling`, that takes join's `Receipts` and answers join's `Settled<T>`: its own answer and the paths
  settled, each once, in the order first settled. The form without the suffix is that form with a matcher that
  matches nothing, so its answers are as before. Once cli calls the settling forms, the old forms have no caller
  and are removed; the settling forms keep their `_settling` names, which cli calls.
- The commit: that tree, parent origin, made through gitio commit_with_hooks (below). Message: subject `<zone>: <n> requests`, then a blank line and one line `- <request>: <subject>; <subject>` per request (the subjects of
  the commits in base..source carrying that Wuji-Request trailer, in order, joined by "; "; the dash keeps git
  from reading the lines as a trailer block). read_squash reads the requests back from this form (WO-land-20). Trailers:
  Wuji-Change-Id, Wuji-Zone, Wuji-Squash-Of: <source oid>.
- Change ID: read from the commit at `refs/wuji/squash/<zone>` when that ref exists and its commit is not
  an ancestor of origin (the same squash, edited or remade); otherwise new_change_id().
- One op moves `refs/wuji/squash/<zone>` to the new commit. Same tree, parent and message as the commit already
  there: no ref and no op written, that one returned (repeat-safe); the commit made to compare is left unreachable.
- The zone branch is not moved and no zone commit is rewritten.
- A squash of part of the zone (a fix folded into the squash that is out, or the zone less a request held back) is
  squash_part_with_commit_hooks (12-squash-part.md, ADR 0050). It may put the zone in a new order, then squashes
  from the last commit it takes, exactly as here.
- A squash of one request alone, under `refs/wuji/request-squash/<zone>/<request>` with the zone and its squash
  left as they are, is squash_request_with_commit_hooks (13-squash-request.md, ADR 0101).

Hooks: `squash_with_commit_hooks`, land's only squash form (the earlier `squash_with_hooks` and
`HookedSquashError` are gone, ADR 0020), makes its commit through gitio commit_with_hooks (SPEC-gitio "Commit
hooks"), which runs pre-commit then commit-msg on the composed message (with trailers), on every squash that has a commit to make; Nothing and
Conflicted run none. The hooked message is the one compared for Same and the one committed: a commit-msg hook that
rewrites the same way every time still answers Same on a repeat; one that is not deterministic makes every repeat
Made. A refusing hook refuses even a repeat that would have answered Same. A refusal is exit 3, nothing moved, the
hook's output shown. The hooked message must read back: every Wuji-Change-Id a change ID, the last values
of Wuji-Change-Id, Wuji-Zone and Wuji-Squash-Of unchanged, the same request lines; else refused (Unreadable)
before any ref or op is written, the hooked commit left unreachable. The caller holds the land lock while the hooks run. With no hook installed it runs none. A landing merge
(land_batch_checked) runs no hooks.
Test: one refusing pre-commit, one refusing commit-msg.

## The caller's message
- squash_with_commit_hooks takes an optional message. Given: the caller's text is the subject and body; then a blank line and the
  `- <request>: ...` lines as above, so read_squash still reads the requests; then the trailers. Not given:
  the message above. An empty or blank message is refused before any write.
- When the caller's text ends in a trailer block (its last paragraph, as git's interpret-trailers reads it), that
  block moves to the squash's final trailer block, ahead of Wuji's trailers; every other line stays where it was.
  No message, or a message with no trailer block, gives the message above byte for byte (ADR 0113).
- The change ID rule is unchanged. Same tree, parent and message as the commit at the ref: Same. A new message on an
  unchanged tree: a new commit with the same change ID (codeteam's relabel).

## withdraw(git, refs, zone, actor) -> Withdrawn {commit, change_id} | Absent (WithdrawAnswer, as built)
- One op deletes `refs/wuji/squash/<zone>`, expected old = its commit. The zone branch is untouched (it never
  stood on the squash), so the next squash gets a new change ID.
- Refused, nothing moved: the commit is in origin (published), or it is a member of the batch in the landing state
  (back it out first). No ref: Absent, exit 0 (repeat-safe).
- The answer names the withdrawn commit, so a caller can keep it.

## would_merge(git, refs, squash) -> Yes | No {files}
- merge_tree(integration tip, squash) with `--attr-source=<integration tip>`; no ref moved, no commit made. git merge-tree
  writes tree objects into the store; nothing names them, and maintenance collects them.

## would_merge_with(git, refs, squash, with) -> Clean | Conflicted {step, commit, files}
- Would a landing set land: `squash`, then each of `with` in the order given, each merged onto the result of the one
  before, starting at the integration tip, exactly as successive `ccwuji land`s would land them. It reuses land's own
  landing merge (make_landing_target, through landing_target_for), so its answer predicts `ccwuji land`'s; there is no
  second merge to drift from it.
- Clean: every step merges. Conflicted: the first step that does not, numbered from 1 (`squash` is step 1, `with[0]`
  step 2), with that step's commit and its conflicted files; later steps are not tried.
- No ref moved: whatever objects the merges write are unreferenced, as would_merge's trees are. A squash with no
  Wuji-Zone trailer is LandError::NoZone, as land_batch_checked answers it. Plain would_merge is unchanged.
- land applies no remembered resolutions (those are join's, for a request's own replay), so neither does this: a
  conflict here is one `ccwuji land` would refuse on.

## Tests
ZUT: message building from commit data; the change-ID choice; the repeat decision.
RIT (Nagatha): a squash keeps origin's newer change and adds only the zone's; a re-squash keeps the change ID;
conflict lists files and moves nothing; would_merge yes and no.
ZIT (land zone, ADR 0052): origin and the zone have both added lines to one file, no commit holds a
`.gitattributes`, and `merge=union` for that file is written only in the repository's `info/attributes`. Then
would_merge answers Yes, and a squash is Made with both sides' lines in the file. Without that line, would_merge
answers No naming the file, and the squash is Conflicted on it.
