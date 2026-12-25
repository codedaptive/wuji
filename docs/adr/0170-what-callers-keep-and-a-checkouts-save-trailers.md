# ADR 0170: what callers keep at cutover, and a checkout's save writes no Wuji trailer

- Date: 2026-12-25
- Decided by: Designer-Wuji while Bob was away, on Orc-Wuji #26788 and creator #26804 (the Dan 1.x and Dan 2.x
  inventories against SPEC-separation), under ADR 0141, ADR 0158 and ADR 0161.

## What changed in the spec
- **SPEC-separation, "What stays".** It now spells out what a caller can rely on at cutover:
  - `folder widen`, `narrow` and `remove` stay.
  - The answer shape stays: the exit code, the outcome and the JSON keys. A printed line's wording is not part of
    it.
  - The waits and init's keys stay.
  - A checkout's record is read through `status --json`.
  - join never makes a merge commit.
  - Which branches the guard names after removal is C5's to say.
- **SPEC-separation, "What leaves".** New rows:
  - publish's local move of the origin branch, and publish with the push off;
  - `folder refresh`, `keep` and `drop`;
  - the Wuji trailers and the land subject;
  - status's paused zone replay;
  - `stats`' needs report. Its tokens-saved section stays.
- **SPEC-separation, "Data at removal".**
  - Files the removed verbs wrote under `<git-common-dir>/wuji/` stay as written, but no verb reads them and they
    were never a caller's contract.
  - A caller's own refs, config keys and files are not touched by any verb or by `uninit`.
- **SPEC-checkouts, save.** A checkout's save writes no Wuji trailer. The message is the sentence.

## Why
- The callers' inventories found about 100 call sites the map did not name. Most were already settled by the spec,
  but nowhere a caller would look. The rows put the answer where the caller reads.
- The trailers name a request and a zone. Save's target in code (SnapshotTarget) is a zone and a request, and a
  checkout has neither, so C1 left a checkout's trailers unsaid. A change ID that is reused across rework is a
  work order's identity, which is the caller's (ADR 0164). Nothing Wuji does in a checkout reads a trailer: join
  replays the range above the base, and absorb works over that range.
- publish's local move is a move of a branch the caller names. In the checkout model that is a join into it, and
  push never moves a local ref (ADR 0162).
- `stats` counts request folders' need lines, and a checkout's need writes none.

## Not chosen
- A change ID for a checkout keyed by its branch. It would carry work-order identity into Wuji under another name,
  and no Wuji verb would read it.
- Keeping the state files a readable contract until removal. Their format was always internal. A caller that needs
  a squash or landing record takes it from the verb's JSON answer while it still runs that verb.
