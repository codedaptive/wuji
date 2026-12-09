# 0065: a step's own refusal has its own op log arm

- Date: 2026-12-08
- Decided by: folders #11276 (from WO-folders-move-inside-op), its pick taken. Written by Designer-Wuji while Bob
  is away.
- Spec changed: SPEC-oplog WO-oplog-1 (apply_protected_with_step's step error); SPEC-folders WO-folders-8 "A
  refused step".

## Why
- **The log said the wrong thing.** A step's error becomes the failed record's why through OplogError's text, and
  the spec let a step give only Git or Io. folders' own refusals (a files move with paths in the way, MoveRefused)
  had no arm, so folders gave them as Malformed, whose text reads "malformed op data: …; Wuji did not write this
  text, so check what did": a refusal recorded as log corruption.
- **An arm whose text is the why.** `OplogError::StepRefused { why }` carries the step's refusal as written; oplog
  never makes one, and it mirrors the record's own `step-refused` result.
- **Not a generic step error.** Letting the step return the caller's own error type would also work, but it
  changes the function's signature and return type, so oplog and folders would have to move together. The arm
  keeps the signature, and folders keeps its own FolderError back through the step as it does now.
- Corrected 2026-12-09 (Orc-Wuji #11409, cli #11406): this first said cli needed nothing, read from develop, where
  both cli matches on OplogError had catch-alls. On zone/cli the lock report's fix-forward had removed the undo
  report's, so cli adds the arm there (exit 5, `refused by its step: <why>`) after oplog's order publishes.
