# 0183: the old refs' list, git's absolute-path judge, paths from a subfolder and a link's target on Windows

- Date: 2026-12-26
- Decided by: Designer-Wuji on Orc's request (#28933) for gitio's squash uykptxqq (develop 6efeb9b75), whose
  findings #1, #4, #5 and #12 asked for these lines. The homes were Orc's (#28664, #28842). Bob away (RD-away); for
  his review.
- Spec changed: SPEC-api ("Three free functions", the wuji-types list, git-memory "A link's target, read back",
  sparse paths "From a subfolder", Tests).

## Why
- **list_old_refs in wuji-api.** oplog's move_old_refs_in and oplog-memory's move_old_refs each held the same
  private list of the refs under `OLD_REFS` and `OLD_BACKUP_REFS`. House rule 1 puts one copy in the lowest crate
  both reach that knows GitRefs, which is wuji-api, as for ADR 0149's two free functions. So wuji-api now has three,
  and the sentence that said it has no other is widened to name the third.
- **git_reads_absolute in wuji-types.** land's windows_absolute judged a hooks path, wuji-types' chain_base and
  resolve_chain judged with `Path::is_absolute`, and gitio's admin_dir_of judged a gitdir the same way. On Windows
  `Path::is_absolute` calls `/srv/hooks` relative, so a chain under `C:/work/repo` became `C:/srv/hooks`, while git
  reads it as rooted on the current drive (SPEC-platforms "On Windows" 11). One pure judge from text and an OS flag
  replaces them all; it takes the flag, not `cfg!`, so one row table proves both rules on every platform.
- **A leading slash from a subfolder.** Run from a subfolder, git takes each sparse or blob path under it and
  refuses a path starting with `/` as outside the repository, not with the patterns text it gives at the top. The
  stand-in now answers the same, and the contract case holds both sides to it.
- **A link's target on Windows.** write_link turns each `/` into `\` on Windows, as git for Windows writes a link.
  Reading the link back gave `\`, so the stand-in's status called a link it had just written changed. git for
  Windows reads `\` back as `/`, so git's status calls it clean. The stand-in follows git (house rule 6). The
  contract row runs on Windows, so a difference from git shows there. Where the turn back happens (Orc #29026,
  Coord-land #29022, same day): the FileSystem readers keep the platform's form, and whoever compares a target with
  a blob turns it through wuji-types' path_text, the one shared conversion, as land already does. A turn inside each
  reader would have been one copy per file system. The order of the comparison (Orc #29055, Kong sev 1 on land
  #29052): path_text of the target first, raw bytes only when path_text fails (a non-UTF-8 target on Unix). Raw
  bytes first would call a Windows entry whose blob holds `a\b` clean, where git for Windows reads the link back as
  `a/b` and calls it changed.
- **Every git reader of a folder's links, not status alone** (Orc #29102, gitio finding tlnqszzr, same day). git for
  Windows turns `\` into `/` in its own readlink, so every git command that reads a link answers `/`: status,
  add and the snapshot it takes, and the check of what is in a checkout's way. git-memory's one walk of a folder feeds
  status_paths, snapshot_tree_excluding and folder_move_plan alike, so the walk gives git's form, and all three
  answer as gitio does on Windows. The FileSystem readers still keep the platform's form; the walk is git-memory
  standing in for git, not a file system reader.

## Not chosen
- A home for list_old_refs in oplog with oplog-memory depending on oplog: a stand-in may not depend on the real
  implementation it stands in for.
- Keeping `Path::is_absolute` and gating the Windows rows: the answer would differ from git's on Windows, which is
  the bug.
- Turning the form in status_paths alone: snapshot_tree_excluding would store a Windows link's blob as `a\b` and
  folder_move_plan would find a link it wrote in its own way, where git stores and compares `a/b`.
