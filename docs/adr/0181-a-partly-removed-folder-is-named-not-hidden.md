# ADR 0181: a partly removed folder is named, not hidden

- Date: 2026-12-25
- Decided by: Designer-Wuji while Bob was away, on Orc-Wuji #28077 (a real leftover on Zeta, creator #28072; traced
  and reproduced with real git by folders, #28076).

## What changed in the spec
- **SPEC-folders WO-folders-8, the teardown, "A remove git leaves part done".**
  - The lock file goes back only into an admin dir that still holds its `gitdir` file. folders never creates the
    admin dir.
  - When git's worktree remove fails after deleting the admin dir, the step answers the new
    `FolderError::PartlyRemoved { path, left }`. It names the folder and what git left under it.
  - The op closes step-refused, so no ref moves.
  - cli answers exit 5, outcome `failed`. The next is to delete the folder by hand, then sweep.

## Why
git's remove deletes the admin dir before it deletes the folder's files. A file it cannot unlink stops it with the
admin dir already gone. folders then wrote the lock file back, and creating its parent remade an admin dir holding
`locked` alone. git no longer listed the folder, so no Wuji verb, sweep or uninit could see it. It stayed on disk
with its `.git` file and the files git could not delete, and nothing named it. Writing back only into an admin dir
that still stands keeps a whole entry locked, as before. A half-gone entry is not rebuilt into something that
hides the folder. Naming the folder and what is left is the one record the user gets, since git has dropped it.

## Not chosen
- Deleting what git left. Those are files git could not delete, and Wuji deletes no file git refused.
- Rebuilding the admin dir so git lists the folder again. Wuji would be writing git's internal layout by hand.
