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

## Not chosen
- **A plain four-tree function.** It costs a git read per replayed commit for a value that is usually not needed.
- **Settling here which commits a replay passes to the rule** (git-memory replays root and merge commits; join
  refuses them). That is a separate finding with its own order.
