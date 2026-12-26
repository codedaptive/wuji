# ADR 0177: a push moves git's record of it

- Date: 2026-12-25
- Decided by: Designer-Wuji while Bob was away, on Orc-Wuji #27661 (gitio #27660, ACCEPT 06 case 6).

## What changed in the spec
- **SPEC-land 08 push_branch, "git's record of the push".** A ref that reached the remote moves the remote-tracking
  ref the remote's fetch refspecs map it to (`refs/remotes/<remote>/<name>` by default) to the id pushed, as plain
  `git push` does. That is the only local ref a push moves. A ref refused, an AlreadyThere, a RemoteAhead and a
  Diverged move none.
- **SPEC-checkouts "Publishing a branch" and "Safety in an existing repository"** name that ref as the one local
  ref a push writes outside `refs/wuji/`.
- **ACCEPT 06 case 6.** `refs/remotes/pub/main` moves twice: the `pushed` run moves it to `main`'s tip, and the
  user's `git fetch` moves it again. The other runs leave it where it was. Before this, the case said only the
  user's fetch moved a remote-tracking ref.

## Why
ccvcslib 1.0.7 moves the pushed branch's tracking ref on every push to a named remote and offers no option to stop
it, as git itself does. The strict line asked Wuji to undo git's normal record of its own push. That record takes
nothing in: the id it holds is the local tip just pushed, so "Wuji takes nothing in from a remote" still holds. A
user who runs `git push` sees the same ref move, so a Wuji push now leaves the repository as a plain push would.
This rule is permanent, not a stopgap until a ccvcslib release: no ccvcslib option is needed.

## Not chosen
- gitio reads the tracking ref before the push and puts it back by compare-and-swap after (Orc's option A). A user's
  `git fetch` between the read and the restore is lost, it reads only one fetch refspec, and the restore is not
  atomic with the push. It risks the user's data to undo a record git makes on purpose.
- Allowing the move only until ccvcslib can switch it off, then going back to the strict line. That adds a
  dependency on a ccvcslib release, and a later rule change, to make Wuji's push differ from git's own.
