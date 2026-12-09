# 0067: an untracked file equal to the incoming one is not in the way

- Date: 2026-12-08
- Decided by: creator #11326 (codeteam-jj's land lane, not required), Orc-Wuji #11328 with its recommendation,
  taken. Written by Designer-Wuji while Bob is away.
- Spec changed: SPEC-gitio "An untracked file the move would write as it is" and the question table's folder_move
  row; SPEC-folders WO-folders-4.

## Why
- **An agent was stuck.** `ccwuji save` first finishes a pending folder move, and the move refused an untracked
  file that the incoming tree holds with the same bytes ("Untracked working tree file ... would be removed by
  merge"). The save failed with exit 5 on every try until the lead deleted its own receipt file. The feature list
  promises no state an agent can get stuck in.
- **The refusal protects work, and here there is none to protect.** A file in the way is refused so the move never
  writes over what someone made. When the file already holds exactly what the move would write, taking it in as
  tracked changes no byte on disk and loses nothing.
- **In gitio, for every caller.** folder_move serves the request folder's move, the zone folder's move after a
  publish and a fill, so the rule sits there once. It is built from questions gitio already asks (the folder's
  files as a tree, q57; old with the named paths from it, q59; each entry's id and kind, q46; set_index, q61;
  then the move), so ccvcslib needs no change; its q62 stays as strict as git's read-tree. Corrected 2026-12-09
  (gitio #11366): this first named write_blob_paths, which writes a tree into the folder, the other way.
- **All or nothing.** Only when the move then goes through does anything change; otherwise the refusal stands,
  naming the path really in the way, and nothing is touched. A tracked path's local edit stays in the way whatever
  it holds, as before, and so does a path staged as added with other content than the incoming one.
- **Refined 2026-12-09 (gitio #11437, Kong and the change reviewer, with real git).** Three corrections to the
  first text, which set the index to `old` with the files and moved from that tree:
  - git 2.56 names only the first path in the way, so taking in only the named paths stalled again on a second
    identical file. Every untracked file equal to the incoming one is taken in at once; each is truly in the way,
    since ignored files never reach the files tree.
  - Setting the index from `old` dropped staged work on paths the move does not touch, and left it dropped when
    the second move refused. The index is now its own tree with the files laid on it, the move still runs from
    `old` (so a staged change it would rewrite is refused, not overwritten), and a refusal puts the index back.
  - A path staged as added whose staged entry already equals the incoming one is never named by git and moves as
    it always did; the repeat after a kill rests on that, so the spec follows git there.
- **When.** Orc placed it after 0.9.3, as creator marked it not required; until then the file in the way can be
  removed by hand, since the move writes the same bytes back.
