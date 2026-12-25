# 0150: one chain-base rule for a hook run in a bare store

- Date: 2026-12-25
- Decided by: Designer-Wuji, while Bob was away (RD-away), on Orc-Wuji's question for WO-land-guard-bare-origin,
  with land's pick (one pure rule in wuji-types) taken. On Bob's review list.
- Spec changed: SPEC-land 06 (how a relative chain finds its base), SPEC-api git-memory (it can be made bare), and
  SPEC-oplog recover (its path form answers as its twin, ADR 0149).
  - One pure rule in wuji-types decides a relative chain's base, and land's chain_hooks and check_chain and cli's
    guard-hook call it. cli's bare_chain_top goes into it.
  - Inputs: toplevel; then, only when toplevel fails, worktree_list's first entry being bare and git_dir being the
    common dir. An absolute chain reads none of them.

## Why

- SPEC-land 06 already said a hook with no worktree resolves against the git dir. It did not say how to tell.
  cli built one answer (toplevel, else the main worktree_list entry's bare), while land read toplevel alone and
  failed in a bare store. Two answers to one question breaks house rule 1.
- The inputs are ones gitio already answers through ccvcslib, so the rule needs no new git query and no new
  ccvcslib pin. `rev-parse --is-bare-repository` would have meant both.
- A toplevel failure alone does not prove there is no worktree. The rule also asks that the store be bare and that
  the run be in the store itself, so a linked worktree of a bare store whose top fails stays a Git failure, as SPEC-
  land 06 says any other failure is.
- A bare git-memory lets land's case be written red first, through the traits.

## What it implies

- One set: gitio (the wuji-types rule and the bare git-memory), land (chain_hooks and check_chain call it, adding
  the git traits it reads), and cli (run_chain calls it, and bare_chain_top and its tests go).
