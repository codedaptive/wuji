# 0138: partners are compared in any order

- Date: 2026-12-24
- Decided by: Designer-Wuji, while Bob was away (RD-away). It reads Bob's rule in ADR 0135 ("Unchanged inputs must
  join without repeating the conflict. Changed partner or zone inputs require remerge") as being about the inputs,
  the zone tip and each partner's side, not the order a caller lists them in. The orchestrator recommended keeping
  the ordered comparison and asking callers to pass the record's order. This ADR takes the other choice, for the
  reasons below, and the choice is on Bob's review list.
- Spec changed:
  - SPEC-join join_on_base_with: `names` are compared with the record's partners by name and side, in any order.
    A remerge takes the record's partners in the record's order, then new ones in the caller's order. A ZIT is
    added.
  - SPEC-cli 05 `folder release`: the answer states the record after each outcome, so a caller needs no status
    call to learn the base.

## Why
- **The loop.** A harness built two partner merges with the same tree, the same zone first parent and the same four
  partners, but with the first two partners swapped. The ordered comparison read the swap as a moved partner. That
  meant a remerge, then Rebased and a stop, every time the caller's order differed from the record's. A caller
  whose order is not stable (one built from a set or a map, or from two sources) never reached the unchanged case.
- **Order is not an input.** A partner merge's content comes from the zone tip and each partner's side. Bob's rule
  asks for a remerge only when those change. A reordered list with every side the same is unchanged inputs, so it
  joins as the unchanged case.
- **One parent order for the record's partners.** The record fixes the order of the partners it holds, and new
  partners follow in the caller's order. The record's partners therefore keep their places however the caller
  lists them, and so does a single new partner, which comes last. Two or more new partners keep the caller's order
  among themselves, so two callers that name them in different orders get different parent orders. This sentence
  first claimed the whole parent order was independent of the caller. Coord-join's preflight showed it holds only
  for at most one new partner, and the wording was narrowed the same day (Coord-join #22626). The rule did not
  change.
- **Callers stay simple.** An ordered comparison would make every caller copy the record's order exactly, a rule
  that fails without any warning. With the order-free comparison, join alone holds the order.
- **Release.** `folder release` takes a request off all its partners, so the record after `released` is
  {`base`, no partners}, and every other answer leaves the record as it was. The spec now says so, so a caller can
  take the base from the answer.

## Not chosen
- **The ordered comparison, documented** (the orchestrator's recommendation). It is a correct rule, but a caller
  that breaks it loops instead of being refused.
- **Refusing a reordered list.** It would turn a harmless difference into a stop that a person has to clear.
