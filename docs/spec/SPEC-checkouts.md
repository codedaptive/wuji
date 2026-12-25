# SPEC checkouts: a sparse checkout and its parent (standalone Wuji, contract C1, ADR 0158)

Bob's scope (creator #26310): Wuji manages sparse checkouts, ancestry, saves, conflicts, immediate-parent merges and
remote publication. It has no recursive advancement. Independent edits that share dependencies land in either order
without full copies. Wuji works without Dan and without a live Ting, and reports VCS facts only (ADR 0156). This file
is the first contract that delivers that scope. Where it and an older section disagree about a checkout, this file
holds. The older sections keep holding for the zone, request and attempt folders they name until later contracts
replace them.

## A checkout
- A **checkout** is a Wuji folder: an ordinary git worktree, sparse to the paths it was given, on a branch of its
  own. Its record names exactly one **parent**: the full name of one local branch (`refs/heads/<name>`). Wuji knows no
  other relation between branches. A checkout has no zone, no request, no work order and no level.
- The parent can be any local branch that exists when the checkout is cut: `main`, a topic branch, or another
  checkout's branch. So checkouts nest to any depth, and each one knows only its parent.
- The record (SPEC-folders' folder record, kind `checkout`) holds `branch` (the checkout's own full ref name),
  `parent` (full ref name), `base` (the parent commit the checkout's own work sits on: the cut's parent tip, then each
  rebase's), `paths` (the sparse paths, as given) and `actor`. It holds no zone, request or partners. `need` adds to
  `paths`.

## ccwuji folder new
`ccwuji folder new <path> --parent <branch> --branch <branch> --paths <path>... --actor <name>`
- **What it makes.** The branch `--branch` at the parent's tip, created through oplog apply (old absent), so it is
  logged and undoable. Then a worktree on it at `<path>`, `--no-checkout`, then the sparse cone of `--paths` and the
  root files (the config's `root_files` when set, else the top-level files only), then the checkout. The steps, the
  two locks (`folders`, then the folder's own) and the cone rules are make_request_folder's (SPEC-folders WO-folders-1,
  ADR 0033, ADR 0109), with the branch name and the start commit given by the caller in place of naming them from a
  zone and a request. The build-output share is make_request_folder's when the parent is checked out in a Wuji folder
  that has build output; otherwise there is none.
- `--paths` takes `.` for the whole tree. It needs at least one path, as a request folder does.
- **Refusals, each before anything is written (exit 3, nothing changed):**
  - `--branch` names a branch that exists: `<branch> already exists; Wuji makes a checkout only on a new branch`. Wuji
    never takes over a branch it did not make.
  - `--parent` names no local branch: `<branch> does not exist`.
  - `--parent` equals `--branch`.
  - `<path>` exists and is not an empty folder.
  - a name that is not a valid branch name (gitio check_ref_format).
- **Answer:** exit 0, outcome `made`, lines `made checkout <path> on <branch>, from <parent> at <commit>` and the
  sparse paths; next `make your change, then ccwuji save`. JSON `path`, `branch`, `parent`, `base`, `paths`.
- The existing `folder request`, `folder zone` and `folder attempts` stay until a later contract replaces them. A
  checkout is not one of them, and their verbs refuse a checkout by its kind.

## The agent verbs in a checkout
status, save, snapshot, save-push, absorb, need, join, resolve and undo run in a checkout as they run in a request
folder (SPEC-cli 02, 03, 04), with these differences:
- **The actor** is the checkout's branch name without `refs/heads/`, from the record.
- **save** commits every change in the checkout's cone, under the save rules the config gives (cap, refused patterns,
  formatter), or their defaults with no config. A checkout has no paths of its own to keep edits inside: what a change
  may touch is the caller's.
- **need** adds paths to the cone and to the record's `paths`. It records no gap and judges no path against any other
  list.
- **status** reports ancestry as facts: the branch, the parent, the base, the parent's tip, how many commits of the
  checkout's own sit above the base, and whether the parent has moved since the base. It gives no advice.
- `--with` (partners) is refused in a checkout: exit 2, usage.

## join in a checkout
The caller holds lock `join-<parent>`, `<parent>` being the parent's branch name without `refs/heads/`, read through
the lock name rule as a zone's join lock is (SPEC-oplog), and has run oplog recover. join reads the parent's tip.
- **Parent at the base:** one op moves the parent from the base to the checkout's tip, a fast-forward only. The
  answer is Joined: `joined: <parent> moved forward from <old> to <new>`, next `nothing to do: the checkout is on its
  parent`.
- **Parent moved:** the checkout's own commits are replayed onto the parent's tip by WO-join-2's rule (the range from
  the later of the record's base and merge_base(parent tip, checkout tip); no commit the parent already holds; no
  origin clip, since a checkout has none). Clean: one op moves the checkout's branch, the folder moves with it
  (move_folder_with_receipts), the record's base becomes the parent tip, and join stops: Rebased, `rebased: <branch>
  moved from <old> to <new>, replayed onto <parent> at <parent tip>`, next `ccwuji join`. The parent is not moved.
- **Conflict:** nothing moves; the conflict state is written; the files are listed; next `ccwuji resolve`, as WO-join-3.
- **Repeat:** a checkout whose tip the parent already holds answers Joined and moves nothing.
- **NothingToJoin** (ADR 0151) holds as for a request.
- **Immediate parent only.** A join moves the parent or the checkout's own branch, and nothing else: never a branch
  above the parent, never a sibling. No verb moves a checkout onto its parent's new tip by itself: that is the
  checkout's own next join.

## Who else sees the parent move
One rule covers every folder that has the parent checked out (ADR 0161): a join never leaves a folder's files behind
its branch, and never writes into a folder that is not Wuji's. A folder that would be left behind is a refusal before
anything moves, never a move followed by a warning.
- **A Wuji checkout on the parent branch** (the parent is itself a checkout's branch) follows the move when nothing
  in it is unsaved. Before any move, join takes that folder's own lock (after `join-<parent>`) and reads its status.
  - **Unsaved changes in its cone:** refused before anything moves, outcome `checked-out`, the line `<parent> is
    checked out in checkout <path>, which has unsaved changes, so moving it would leave them behind the branch`, next
    `cd <path> && ccwuji save, then repeat the same command` (the next reaches that folder by cd, ADR 0085). Nothing
    moves.
  - **Clean:** the parent moves, then the folder moves from the old tip to the new one under the lock it still holds,
    by the zone folder's move (SPEC-cli 06 "Zone folders follow their branch", ADR 0057).
  - **That folder's move still fails** (an edit written between the status read and the move, or a git failure):
    the ref move stands, since moving it back is a backward move, and join adds the line `checkout <path> not moved:
    <why>`. The folder is then behind its branch, and its own agent verbs finish the move first, as a keep's
    unfinished move is finished (ADR 0073), by the integration folder's rule (SPEC-cli 06: the folder's index tree
    equals the tree of the old value of the last op that moved its branch). Until it is finished, save in that
    folder refuses, exit 3, naming the files in the way, so no commit there can undo the move.
- **Any other worktree attached to the parent** (a worktree that is not a Wuji folder, such as the repository's
  main folder with `main` checked out): join refuses before anything moves, as ADR 0157 refuses publish: outcome
  `checked-out`, one line per path, `<parent> is checked out at <path>, so moving it would leave that checkout's
  files behind the branch`, next `git -C <path> switch --detach, then repeat the same command`. The check is SPEC-land
  04's attached_checkouts, here for the parent.
  This keeps creator's disposition for attached checkouts (refuse, no automatic sync of a folder Wuji does not own).
  The repository's main folder is the common case: with the parent checked out there, every join into that parent
  is refused until the folder is detached or moved to another branch. Wuji does not detach it.
- **The guard.** When the guard is installed and holds the parent (the origin, integration or a protected branch),
  join's move goes through the guard as every Wuji op does. The guard holds VCS protections only (SPEC-land 06, ADR
  0160): join's op lists the parent's move, so it passes, and no evidence rule is asked of it. Evidence stays a check
  of land, publish and publish-hotfix alone.

## Configuration
- A checkout needs no zone and no landing configuration. `ccwuji init --actor <name>` alone writes a config: `--origin`,
  `--integration` and `--remote` become optional. A verb that needs one of them (the landing verbs, save-push's
  remote) refuses with exit 2, bad-config, naming the key and next `ccwuji init --<key> <value> --replace`.
- The checkout verbs also run with no config at all, on the defaults (SPEC-cli 01 "Config"). They never write one.

## Safety in an existing repository
- Wuji writes only: the branches it makes, the parent a join moves, its folders, its records and refs under
  `refs/wuji/` and `<git-common-dir>/wuji/`, and the worktree entries of its folders. It never rewrites, deletes or
  moves a branch it did not make, except a parent moved forward by a join.
- Nothing is moved backward and nothing is forced. Every move is an op with its old value checked, so a branch moved
  by someone else meanwhile is refused (exit 4), never overwritten.
- A worktree that is not a Wuji folder is never written to. A move that would leave any folder's files behind its
  branch, Wuji's or not, is refused before it is made (above).

## No outside program
No checkout verb starts or reads Dan, Ting, Jin or any program but git, with one exception: save runs the formatter
the repository's own config names (the save rules above), as save does in every folder. With no formatter configured,
save starts none. A team setting such as `CODETEAM_SESSION` changes no answer of a checkout verb.

## Orders
| Order | What | Needs first |
|---|---|---|
| WO-folders-checkout | the `checkout` record kind and make_checkout_folder (branch and start given) | nothing |
| WO-join-checkout | join and resolve on a parent ref in place of a zone name; no partners, no origin clip | nothing |
| WO-cli-checkout | `folder new`, the agent verbs in a checkout, the attached-parent refusal, init's optional keys | the two above |
| ACCEPT-6 | the standalone drive (ACCEPT 06) | WO-cli-checkout |

## Tests
- ZUT: the record's encode and decode for a checkout; the refusals of `folder new` as data; the join decision (parent
  at base, moved, conflict, repeat) from the tips as data.
- ZIT: folders, a checkout made on a throwaway repository is sparse to its paths and on its branch; join, the four
  join cases on a throwaway repository, with a grandparent branch left unmoved in each; a parent checked out in a
  Wuji checkout with an unsaved change is refused with nothing moved, and after a save there the join moves the
  parent and that folder follows; save in a folder left behind its branch refuses until the move is finished.
- End to end: ACCEPT 06.
