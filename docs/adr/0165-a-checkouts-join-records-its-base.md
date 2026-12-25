# ADR 0165: a checkout's join records its base, and the checkout's folder rows

- Date: 2026-12-25
- Decided by: Designer-Wuji while Bob was away, on Orc-Wuji #26686 (Coord-join #26667, Coord-gitio #26670), under
  ADR 0158.

## What changed in the spec
- **SPEC-checkouts, SPEC-join WO-join-7.** A checkout's join entry point is join_checkout_settling (built on
  zone/join, c6d330292), JoinOps' join_checkout. Its rebase op, and resolve's final op for its pause, record
  `base_before` and `base_after` as a request's do, with no partners. Undo and a killed rewrite restore the record's
  base from them, as for a request.
- **SPEC-api.** FoldersOps gains make_checkout_folder_waiting, read_checkout_record and rewrite_checkout_base;
  JoinOps gains join_checkout.
- **SPEC-checkouts, the record.** `branch` and `parent` are full ref names (`refs/heads/...`), as join takes them.

## Why
The caller writes the record's base outside join's op. Without the base in the op, undoing a checkout's rebase
would put the branch back but leave the base at the parent's tip, so the next join would replay from the wrong
boundary. Requests already carry the base in their ops for this reason (WO-join-7); a checkout reuses that rule
rather than adding a restore step of its own.
