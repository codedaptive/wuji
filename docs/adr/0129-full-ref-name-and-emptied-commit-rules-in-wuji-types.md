# 0129: the full ref name rule and the emptied-commit rule live in wuji-types

- Date: 2026-12-23
- Decided by: Designer-Wuji, while Bob was away (RD-away), on Orc-Wuji's request after two review findings:
  - wuji-types' public check_full_ref_name and NotFullRefName landed on develop with no spec line;
  - git-memory's replay copies join's emptied-commit rule.

  On Bob's review list.
- Spec changed (SPEC-api, wuji-types):
  - `check_full_ref_name(refname) -> Result<(), NotFullRefName>`: Ok exactly when the name starts with `refs/`,
    as written. `NotFullRefName`'s text is `not a full ref name`. check_ref_moves gives that text as BadMove's
    reason, and gitio's own full-name checks call it.
  - `dropped_as_emptied(merged_tree, running_tip_tree, source_tree, parent_tree)` moves from join to wuji-types.
    It is true when the merged tree equals the running tip's tree and the source commit's parent's tree differs
    from its own. The parent's tree is read through a closure, only when the first test holds. join's replay and
    git-memory's replay both call it.

## Why
- **One home for each rule** (house rule 1). The full-name check had a public home in wuji-types with nothing in
  the spec to say what it promises, so gitio could not build to it. The emptied-commit rule had two copies, one in
  join and one in git-memory's replay, which could drift. A stand-in that drifts from the real replay proves
  nothing. wuji-types is the lowest crate both reach.
- **The closure keeps join's cost.** join reads the parent only when the merged tree equals the running tip's.
  A plain four-tree function would make every replayed commit read its parent. Through gitio, that is one more git
  call per commit.

## Amendment: which commits git-memory's replay takes (2026-12-23)
- Decided by: Orc-Wuji, on gitio's pick. Spec lines by Designer-Wuji (RD-away), after checking git 2.54.0 in a
  throwaway repository. On Bob's review list.
- Spec changed (SPEC-api, git-memory "Merges"): replay passes a root commit through the emptied-commit rule and
  drops it when emptied. It refuses a merge commit before writing anything, exit 128, with git's `fatal: replaying
  merge commits is not supported yet!`. The merge refusal is a contract case on gitio and git-memory. The root drop
  is not, as the emptied-commit rule is not, since git's answer depends on its version.
- Why: a stand-in that replays what git refuses proves nothing (house rule 6). git-memory replayed merge commits and
  kept emptied roots, where git 2.54.0 refuses the first (exit 128) and drops the second (exit 0, nothing written).
  That settles the separate finding named under "Not chosen" below, for git-memory. join keeps its own refusal of
  root and merge commits.

## Not chosen
- **A plain four-tree function.** It costs a git read per replayed commit for a value that is usually not needed.
- **Settling here which commits a replay passes to the rule.** That was a separate finding with its own order. The
  amendment above settles it for git-memory: an emptied root is dropped and a merge is refused, as git 2.54.0 does.
  join keeps its own refusal of root and merge commits.
