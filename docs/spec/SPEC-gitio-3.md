# SPEC gitio, third order

Same rules as SPEC-gitio.md: Returns governs. Before step 2 each operation was one wrapper and one pure parser,
passing `--end-of-options` and `--`; since step 2 those are ccvcslib's, as the next line says.
Needed by oplog 1b, folders, snapshot and join.
Each operation below asks the ccvcslib question SPEC-gitio.md's "Step 2" table names; the
Returns column still governs, and the git column says how ccvcslib answers.

## WO-gitio-3: more typed operations
| Operation | git | Returns |
|---|---|---|
| read_ref | `show-ref --verify <full refname>` (git 2.56: absent = exit 128 with `fatal: '<name>' - not a valid ref`; exactly that text is None, any other failure an error; git gives the same answer for a corrupt ref, so read_ref cannot tell the two apart) | Option<Oid>; full names only, never short-name lookup |
| check_ref_format | `check-ref-format <full refname>` (exit 1 = bad, an answer) | bool |
| git_dir | `rev-parse --path-format=absolute --git-dir` in a folder | the folder's own git dir (per worktree) |
| head | `symbolic-ref -q HEAD` and `rev-parse HEAD` in a folder | (Option<branch ref>, Option<Oid>) |
| commit_info | `log -1 -z --no-show-signature --encoding=UTF-8 --date=raw --format=%H%x00%T%x00%P%x00%an%x00%ae%x00%ad%x00%B --end-of-options <commit> --` | tree, parents, author (name, email, raw date; never rewritten by .mailmap, and passed back to commit_tree unchanged), message (WO-gitio-3c, for join's replay). The author is returned as git printed it; an empty date is passed through as empty and never refused here, since snapshot reads tree and parents through this call |
| rev_list | `rev-list --reverse --topo-order <base>..<tip>` | Vec<Oid>, oldest first |
| merge_base | `merge-base <a> <b>` (exit 1 = none) | Option<Oid> |
| patch_id | `diff-tree -p --root --diff-merges=first-parent <commit>` with every option, config and environment that shapes the patch text pinned, piped in memory to `patch-id --stable` (M7, published 5ce49414) | Option<PatchId>: the change against the first parent (a root against the empty tree); None for an empty change; the same change on any base gives the same ID, whatever the message, author or dates; a git failure is an error, never None |
| sparse_add | `sparse-checkout add -- <paths>` (updates the folder's files itself) | ok; an empty path or one holding a line break is refused before git (git writes it raw and the folder silently leaves cone mode); sparse_set refuses the same |
| sparse_list | `-c core.sparseCheckoutCone=true sparse-checkout list` (C-quoted lines, unquoted by the parser) | Vec<path>; a folder not in cone mode is refused, never read as paths |
| folder_move_with_receipts(folder, old, new, receipts) | `update-index -q --unmerged --refresh`, then `read-tree -m -u --end-of-options <old> <new>` in a folder (two-tree merge; index and files move, HEAD does not; refuses if a local change, staged change or untracked file would be lost) | Moved, or Refused(paths) with nothing changed, except that a receipt deleted before the refusal stays deleted (SPEC-gitio "An untracked receipt in the way is overwritten", ADR 0089). `receipts` is `&dyn Fn(&Path) -> bool`, on paths from the top of the working copy. There is no form without `receipts`: a caller with none passes a predicate that matches nothing. git 2.56 names only the first path in the way; q62 names that one and every other path the move changes that differs locally, and gitio leaves out each whose index entry is already `new`'s, which git keeps (SPEC-gitio "What a refusal names"). An untracked file in the way that is not ignored is Refused, unless it is absent from `old`'s tree and the index and holds `new`'s bytes and mode: that one is kept and tracked (SPEC-gitio "An untracked file the move would write as it is", ADR 0067); one whose path the caller's `receipts` predicate matches is overwritten by `new`'s version (SPEC-gitio "An untracked receipt in the way is overwritten", ADR 0089); one the predicate matches that `old` holds and `new` does not, absent from the index (a removal candidate), is deleted, so the path ends absent as `new` says (same section, ADR 0104); an ignored one is overwritten, as git does (an ignored file is outside Wuji's record of work: snapshots leave it out, so it is never saved and not protected here) |
| status_paths | `status --porcelain=v2 -z --untracked-files=all --no-renames` in a folder (a rename is its old path deleted and its new path added, as changed_files) | changed, untracked, conflicted paths |
| nested_pins | `ls-files -z -s --full-name -- :/` in a folder (q20 `nested_repository_pins`; ADR 0069) | Vec<NestedPin {path: PathBuf, commit: Oid}>: each nested repository the folder's index records, from any folder of the working copy, each once, sorted by path, its path from the top with git's forward slash, and the commit it pins (an unmerged one: its merged entry's, else its lowest stage's); none gives an empty list; writes nothing |
| write_blob_paths | `checkout --end-of-options <tree> -- <paths>` in a folder, `GIT_LITERAL_PATHSPECS=1` | ok: the tree's version of the named paths in the files and the index, over local edits; an empty list writes nothing and is Ok, as SPEC-gitio Step 2 says ccvcslib's q63 answers (gitio #15756, Orc #15757); a path the tree lacks is the error `not in tree: <path>`, with no exit code, and nothing is written |
| tree_entry | `ls-tree -z --full-tree --end-of-options <tree> -- <path>` (q46, which answers an entry of every kind, a folder's among them) | Option<blob Oid>: a file's or a link's blob, None when the path is missing. A folder's or a nested repository's path is refused by gitio, not by q46 (tree_entry_typed's NotABlob, a GitError here); tree_entry_kind (SPEC-gitio) answers the kind of any entry, Folder included |
| maintenance | `maintenance run --task=gc` | ok; also ok, silently, when another maintenance holds git's lock |
| tree_with_paths_answered (SPEC-gitio Step 2) | temporary index (`GIT_INDEX_FILE`): `read-tree <base>`, each path set to `<from>`'s entry or removed when `<from>` lacks it, `write-tree` | tree Oid: `base` with the named paths taken from `from`; no folder or real index touched (WO-gitio-10, for resolve). Refused before any temp index: a path that is a folder in `from`; a path `from` lacks that is a folder in `base`; overlapping paths; a path not spelled as git stores it (leading or trailing `/`, an empty, `.` or `..` part); an empty path or one holding NUL |
| set_index | `read-tree --end-of-options <tree>` in a folder, on its real index, no `-m`, no `-u` | ok: the folder's index is that tree; files and HEAD untouched; repeat-safe; a sparse folder keeps its skip-worktree bits (for save) |

## Tests
As SPEC-gitio.md: parsers in ZUTs on captured bytes; each operation in gitio's ZITs on a throwaway repo,
including folder_move_with_receipts refusing over a local edit and read_ref never resolving a short name. folder_move_with_receipts's receipts
(ADR 0089), in a ZIT on a throwaway repository with a partial folder whose paths leave out the receipts' folder:
an untracked receipt holding other bytes than `new`'s, in the way of the move, is overwritten and the move goes
through; an untracked file the predicate does not match, beside it, is still refused, naming that path, with the
receipt deleted and the index as it was; a predicate that matches nothing refuses both. Its removal candidates
(ADR 0104), in a ZIT on a throwaway repository: `old` tracks a receipt, `new` drops it, the index lacks it and the
folder holds an untracked copy; a copy holding other bytes than `old`'s and one holding the same bytes (found where
`new` differs from `old`, SPEC-gitio step 1, since F does not differ from `old` there) are each
deleted and the move goes through with the path absent; the same shape on a path the predicate does not match is
Refused, naming it, with the file left.
