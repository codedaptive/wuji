# 0053: remembered resolutions, which replays read them, and the folder after a fill

- Date: 2026-12-08
- Decided by: Coord-join's questions while building WO-join-remember (#10345, #10366, the second with a sev 1
  point from Kong's check), on SPEC-join WO-join-5, which said only how a resolution is keyed and that replay fills
  a known key. Orc-Mortar cut the order once M10 closed and step 6 waited on codeteam's switch, since WO-join-5 was
  already in the spec and unbuilt, and Bob's PLAN-finish-wuji puts remembered resolutions after the release.
  Written by Designer-Mortar while Bob is away; Coord-join's picks are kept where the code and the spec agree with
  them, and changed where they do not.
- Spec changed:
  - SPEC-join WO-join-5: a key needs all three blob ids, so a path missing on a side is neither recorded nor
    filled; a resolution that deletes the path records nothing; a remembered blob the repository no longer holds is
    unknown, never an error. The store is read only by a request's own replay in join (replay as join,
    join_on_base, join_on_base_with and release_partners run it, and resolve's continued replay); absorb's rewrite,
    replay_mapped and replay_mapped_by_id read none. First joined on zone/orc as dc9ff8a3.
  - SPEC-join WO-join-5, "When a resolve records" (Coord-join #10413): a resolve records its round's resolutions
    after its continued replay, once the round is accepted, so they fill from the next round or join on.
  - SPEC-join WO-join-3: folder_tree stands for the folder as the join left it and takes no path from the new tip,
    so a filled path keeps the old tip's version there and the folder move carries it to the new tip.
  - SPEC-join Tests: one ZIT line for the store, the boundaries above and the folder after a fill.
  - SPEC-land 05: the after-publish zone moves are named as join's replay_mapped, as built, which applies no
    remembered resolutions.

## Why
- **Three blob ids or no key.** WO-join-5 defines the key as base, ours and theirs blob ids, and the value as a
  blob. A path added on both sides or deleted on one has no blob on a side, and a deleting resolution has no blob to
  remember. Leaving those conflicted is what a join does with no store, so nothing new can go wrong. A blob that
  `gc` has pruned since it was recorded is the same case: the path is conflicted as before, and the join does not
  fail over a cache.
- **A request's own replay only.** SPEC-land 01 already said land applies no remembered resolutions: those belong
  to join, for a request's own replay. replay_mapped and replay_mapped_by_id have no caller in join; land's
  after-publish zone move (move_zone.rs) and its squash of part of a zone (reorder_zone.rs) are their only callers.
  A landing step that silently fills a conflict from a store no commit holds would answer differently in another
  repository, from state no reviewer sees. Coord-join's first pick had both read the store; it changed.
- **A resolve records once its round is accepted.** Recording before the continued replay would let a later commit
  of the same resolve fill from this round's entries. For the same path that cannot happen: once a commit's
  conflict there is resolved, a later commit's base for the path is that commit's own version, so the same three
  blobs would mean that commit left the path as its parent had it, and a path a commit leaves alone does not
  conflict. Only another path with the very same three blobs could gain. Recording after keeps a resolve refused
  for a marker, a folder or a tree from writing the store. A refusal after the record leaves entries that the
  agent's resolution made. A repeat records them again unless the state already holds the new tip, in which case
  it finishes from that state (corrected on join #10492: resolve_on_base saves the state before its final op).
- **absorb reads none.** Its rewrite must end at T's tree with only the folded hunks, or it refuses as Mismatch
  (WO-join-10, "The check"). A conflict in that rewrite is how absorb learns that a fix sits beside a later
  commit's change and must be left. A fill would hide that and put content into the rewrite that the fix never
  held.
- **folder_tree is the tree the move starts from.** The move is a two-tree merge from folder_tree to the new tip
  (SPEC-folders WO-folders-4): a file that matches folder_tree moves to the new tip, and one that does not is kept
  as a local edit. A filled path was never written to the folder, so the folder holds the old tip's version, which
  is what folder_tree holds, and the move brings the remembered blob in. The check's finding assumed the folder
  ends at folder_tree; Coord-join's pick, a filled path taken from the new tip, would have caused the very undo the
  check feared. The text now says which tree it is, and a ZIT holds the result. No code changes.
- **Not chosen:**
  - Filling in every replay, land's and absorb's included: see above.
  - Recording a key with an empty side, or a deletion as a resolution: a new store shape that WO-join-5 does not
    describe, with no request for it.
  - Counting a filled path as resolved in this join for folder_tree.
  - Recording before the continued replay, as git's rerere records before a rebase continues.
