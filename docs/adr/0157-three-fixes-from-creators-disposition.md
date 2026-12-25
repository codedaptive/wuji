# ADR 0157: three fixes from creator's disposition: attached checkouts, the measure error's entry, partner first

- Date: 2026-12-25
- Decided by: creator's disposition #26281 under existing scope, closing Q-publish-checkout, Q-measure-error-path
  and Q-partner-file-loop. It is not a personal ruling by Bob. Its words: "Use minimal refusal before moves that
  would leave an attached checkout stale, name the path. Preserve working synchronized cases. No auto-sync
  feature." "Restore actual failing entry in existing error, preserve error kind, no API change." "Apply ADR 0135.
  Preserve resolutions on unchanged inputs. Only for a reproduced unavoidable partner-first conflict, refuse before
  movement naming partner and files, no repeat pause or blanket ban on overlap."
- Written by: Designer-Wuji. Each is a bug fix with no new feature.

## What changed in the spec
- **SPEC-land 04, 11 and 14; SPEC-cli 06.** publish (with push on or off), publish-hotfix and a promote that moves
  its local branch refuse, before their first write, when a worktree has the branch they move checked out:
  `CheckedOut {branch, paths}`, exit 3, outcome `checked-out`, naming each path, next `git -C <path> switch
  --detach, then repeat the same command`. Into a guarded origin on this machine the origin's worktrees are checked
  too. The integration folder and the zone folders still follow their branches. SPEC-land 14's "best detached" line
  is replaced.
- **SPEC-api (FileSystem's measure_tree).** An error other than an entry gone mid-walk keeps its ErrorKind, and its
  text names the entry that failed: `<entry path>: <io text>`. No type changes.
- **SPEC-join "Unchanged inputs"; SPEC-cli 03.** In the unchanged case, a replay conflict on a file a recorded
  partner changes is `PartnerFirst {partners}`, exit 3, outcome `partner-first`: nothing moved, no paused state, the
  resolution kept, each partner named with its files, next to join once the partner's work is on the zone. Any
  other replay conflict pauses as before, and a clean replay joins as before.

## Why
- A branch Wuji moves with `git update-ref` skips git's guard for a checked-out branch, so a checkout attached to it
  went stale (two reproduced cases, creator #19159). Refusing is the minimal fix; moving the checkout would be the
  auto-sync feature the disposition rules out.
- Since wave 3 set B, measure_tree answered a bare io::Error, so disk and sweep named only the folder, not the file
  inside that failed.
- A member whose own commits edit its partner's file cannot replay onto the zone without that partner, so it paused
  on every join and asked for the same resolution again. Refusing keeps the resolution and costs nobody a resolve.

## What did not change
- The integration folder's and zone folders' moves, and their refusals.
- measure_tree's signature, its gone-mid-walk rule, and folders' FolderError.
- ADR 0135's other cases, PartnersConflicted, and the moved case's remerge.
