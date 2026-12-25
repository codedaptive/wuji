# 0153: replay re-makes a bridge merge and refuses every other merge

- Date: 2026-12-25
- Decided by: Designer-Wuji, while Bob was away (RD-away), on Orc-Wuji #24667 (priority one, from creator #24648 and
  Director #24657). Orc's recommendation was taken, with the tree made exact. On Bob's review list.
- Spec changed: SPEC-join WO-join-1, and SPEC-api's line on join's merge refusal.
  - A merge commit whose tree equals its first parent's is a bridge merge, kept for a partner's ancestry. Replay
    re-makes it on the running tip: the running tip's tree, the running tip as its first parent, the original's
    other parents, and its message, author and trailers.
  - Every other merge commit, and every root commit, is refused as before. A range that holds a bridge replays by
    the fallback, since native replay refuses every merge.

## Why

- Ting's store paused in a zone replay after a publish. Its range holds two bridge merges, 56b2122733 and
  24a7678edc. join refused them as merges before any tree compare, so the replay could neither finish nor be
  continued, and the 23 resolutions it had staged sat waiting.
- A bridge merge carries no content. It is "a commit already empty at its source", which WO-join-8 already keeps.
  Re-making it keeps the partner ancestry it exists for, and it can never conflict. A merge that carries content
  would need a real merge replay, and that stays refused, so nothing else changes.
- Its tree is the running tip's, not the original's. The original tree is the first parent's before the replay, so
  keeping it would undo every replayed change below the bridge.

## What it implies

- join: replay_commit and the fallback re-make a bridge merge, and a range holding one goes to the fallback.
  replay_mapped maps it.
- land: the zone replay and its continue use it, keeping the resolutions already staged. A fixture with a bridge
  merge in the range proves it before Ting's store resumes.
