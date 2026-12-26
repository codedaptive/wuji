# ACCEPT-6: standalone Wuji (ADR 0158; SPEC-checkouts)

The drive's shell is ACCEPT 00's: throwaway repositories only, the shipped binary as a child process, outcomes
asserted, never timing. Every check reads state with plain git. The step always runs once ACCEPT-6 is built.

## The repository
- A throwaway repository on `main` holding 200 files: `edit/a/` 20 files, `edit/b/` 20 files, `deps/` 100 files that
  both edits read, 59 more files under `other/` that neither checkout holds, and one top-level file, which every
  checkout's cone holds as a root file. A branch `grand` is made at
  `main`'s first tip, standing for a branch above `main` that no Wuji record names: it must never move.
- The repository's main folder is detached (`git switch --detach`), so no worktree outside Wuji is attached to
  `main`. Case 5 attaches it on purpose.
- `ccwuji init --actor accept` only: no origin, integration, remote, zone or evidence key.
- **Ref checks.** Every "no ref moves", "unchanged" and "no local ref moved" below reads the refs outside
  `refs/wuji/`. Wuji writes its own records there (SPEC-checkouts "Safety in an existing repository"): a save's
  snapshot under `refs/wuji/snap/` (SPEC-cli 02) among them. The check of the remote in case 6 reads
  `refs/wuji/evidence/` as written.
- The PATH the drive gives `ccwuji` holds git and nothing named `dan`, `ccting`, `ccjin` or `mootx01`, and no
  `CODETEAM_SESSION` is set.

## Cases
1. **Two sparse checkouts sharing dependencies.** `ccwuji folder new ../a --parent main --branch work-a --paths edit/a
   deps` and the same for `../b`, `work-b`, `edit/b`. Each folder is sparse (gitio is_sparse): it holds `edit/<x>/`,
   `deps/` and the top-level files, and no file of `other/` or of the other's `edit/`. No full checkout and no clone is
   made: the store's object directory is the only one.
2. **Either order, A first.** Each changes its 20 files and runs `ccwuji save`. `ccwuji join` in `../a` answers
   Joined: `main` moved to work-a's tip. `ccwuji join` in `../b` answers Rebased (work-b replayed onto `main`, no
   conflict), then a second `ccwuji join` answers Joined. `main` holds both changes, and `deps/` is unchanged.
3. **Either order, B first.** A fresh repository, the same steps with `../b` joined first: the same end, `main`'s tree
   equal to case 2's.
4. **Immediate parent only.** A checkout `../c` cut from `work-a` (`--parent work-a`) saves and joins: `work-a` moves,
   and `main` and `grand` do not. In every case, every ref outside the checkout's branch and its parent is read before
   and after each command and is unchanged (`grand` always; `main` in this case). `../a`, which has `work-a` checked
   out, follows the join: its HEAD and files are at `work-a`'s new tip and its status is clean. Before that join, a
   run with an unsaved change in `../a` answers exit 3, `checked-out`, naming `../a`, and no ref moves; after
   `ccwuji save` in `../a`, the join in `../c` goes through (Rebased onto `work-a`, then Joined).
5. **An attached parent is refused.** The main folder is switched to `main`; a join that would move `main` answers exit
   3, `checked-out`, naming the main folder, and no ref moves. After `git switch --detach` there, the same join goes
   through.
6. **Publishing the parent** (ADR 0162). A throwaway bare repository is added as git remote `pub`. After case 2,
   `ccwuji push main --remote pub` answers `pushed`, and `git ls-remote pub refs/heads/main` reads `main`'s tip; a
   second run answers `already-pushed`. Then a second clone of `pub`, outside Wuji:
   - **Ahead.** It commits on top of the remote `main` and pushes it. Wuji takes nothing in from a remote, so a
     commit this repository has never fetched cannot be shown to contain local `main`'s tip (SPEC-land 08 counts it
     as Diverged). The user first fetches it with plain git, `git fetch pub main`. `ccwuji push main --remote pub`
     then answers exit 0, `remote-ahead`, and the remote still holds the second clone's commit.
   - **Diverged.** It commits on `main`'s first parent, so the new commit does not contain local `main`'s tip, and
     force-moves the remote `main` there. `ccwuji push main --remote pub` answers exit 3, `remote-diverged`, and the
     remote still holds that commit.
   No ref under `refs/wuji/evidence/` is on the remote. No local branch and no ref under `refs/wuji/` moved in this
   case. Two things moved `refs/remotes/pub/main`, and nothing else moved it or any other remote-tracking ref: the
   `pushed` run, to `main`'s tip (git's own record of a push that landed, as plain `git push` makes it; ADR 0177),
   and the user's `git fetch`. The `already-pushed`, `remote-ahead` and `remote-diverged` runs leave it where it was.
7. **Facts only.** No answer in cases 1-6 has a line or a next that tells the caller to run, wait for or judge tests
   (ADR 0156), and none names a zone, request or work order. A usage refusal counts as an answer here, and it names
   only its own verb's forms (SPEC-checkouts "The agent verbs in a checkout", ADR 0172). `ccwuji help` is not run
   in cases 1-6: until removal it still lists the zone and landing verbs, in the group marked as leaving (ADR 0166).

## Report
One block, PASS / FAIL, one line per case, as ACCEPT 00's report gives.
