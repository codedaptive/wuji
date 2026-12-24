# 0137: a cone path is judged by the tree the folder moves to

- Date: 2026-12-24
- Decided by: Designer-Wuji, while Bob was away (RD-away). This is Kong's pick from his review of folders'
  refresh-partner-cone request, and the orchestrator recommended it.
- Spec changed: SPEC-folders WO-folders-1 "What goes to git's cone". A path is a file when the index or the
  reference tree holds it as a file. The reference tree is HEAD's by default, or the target's tree when the cone
  is set for a commit the folder moves to: set_zone_paths' optional target (cli's refresh onto a partner merge),
  or a zone restart's start. remake_orphans judges by the remade commit's tree alone. Elsewhere the index is
  always judged first.

## Why
- **The gap.** The spec judged a path by the index or HEAD's tree. When a zone folder is refreshed onto a partner
  merge, its cone is set before HEAD reaches the merge. A file that only the partner's side holds is then in
  neither the index nor HEAD's tree. So it went to git as it was asked, as if it were a folder, not replaced by
  its parent folder, and cone mode takes folders only. The tree that counts is the tree of the commit the folder
  is moving to.
- **The same reason the index counted already.** The spec took the index as well as HEAD because a folder move
  sets the index before HEAD follows. A target given for the move is the same idea one step earlier: the commit
  the folder is going to, named by the caller who is moving it.
- **The index stays in.** A path the agent has staged as a file counts as a file whatever the tree says, so a set
  never hides staged work.
- **remake_orphans** remakes a folder from a commit. Its own tree is the only truth it has, so it judges by that
  tree alone.

## Not chosen
- **The target's tree in place of the index.** A file staged in the folder but not in the target would go to git
  as a folder, which is the same fault in the other direction.
- **Setting the cone again after HEAD moves.** That is a second sparse set on every refresh, and the files are
  missing between the move and the second set.
