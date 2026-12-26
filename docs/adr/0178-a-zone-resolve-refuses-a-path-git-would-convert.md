# ADR 0178: a zone resolve refuses a path git would convert

- Date: 2026-12-25
- Decided by: Designer-Wuji while Bob was away, on Orc-Wuji #27748 (gitio #27746; creator #27740: moot uses LFS
  and LF normalisation, and develop 45cc62fb3 stays undeployed).

## What changed in the spec
- **SPEC-land 05 resolve_zone_replay, "A path git would convert".** After the marker check and before anything is
  committed, a conflicted path is refused when `git add` would store something other than its bytes:
  - a `filter` (LFS among them), `ident` or `working-tree-encoding` attribute;
  - or a `text` (set or `auto`) or `eol` attribute on bytes that hold a CR LF.
  The refusal is the new `ZoneResolveError::Converted { paths }`. Nothing moves and the pause is kept.
- **SPEC-cli 03, a zone folder's resolve.** It words Converted, exit 3: a line per path with why, and a next. The
  next is to save LF endings when line endings are the only cause; otherwise, that Wuji cannot yet commit a filtered
  file and the zone stays paused.

## Why
A zone resolve commits each conflicted path from the folder's bytes (the zone resolve folder-bytes change, on
Orc #27531). Those bytes go in through gitio's write_blob, which converts nothing (SPEC-gitio). For a path git would
convert, that commits an LFS file's whole body where git stores a pointer, or CR LF where git stores LF. The commit
then differs from every other commit of that file, and every later diff and merge over it is wrong. The write that
converts as git add does needs a ccvcslib call (write_blob_for_path) that will not ship before Dec 28. Until then,
refusing writes no wrong bytes and loses nothing: the pause and the folder's files stay as they are.

Line-ending attributes refuse only on bytes that hold a CR LF, since git stores a file with LF endings as it is.
Repositories that normalise every file (`* text=auto`, as moot does) can still resolve most conflicts. A binary file
that `text=auto` would leave alone but whose bytes hold CR LF is refused too: that refuses more, never less.

## Not chosen
- Leaving it as is. Wrong bytes in a zone's history reach origin at the next squash, and nothing in Wuji notices.
- Refusing every path with a `text` or `eol` attribute. With `* text=auto`, every zone resolve in such a repository
  would refuse, though most files are already stored as they are.
