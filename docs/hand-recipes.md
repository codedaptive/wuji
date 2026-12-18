# Wuji hand recipes

Used only under house rule 2 (METHOD-bootstrap-bypass-2026-12-18): a fix to Wuji, or to the tool stopping it, cannot
pass a step because the fault it fixes stops that step, and going back to the last working version does not clear it.
The Orc does that one step by hand, keeps every check that still works, and labels the evidence "by hand". After it:
one moot note in `codeteam/records` (commands, evidence, what was put back, the commit to go back to); once the fix is
installed, the skipped step is run again through the tool.

Write the steps of a recipe into a script file in your scratch folder and run the file, so step "put back" runs even
when an earlier step fails (`trap ... EXIT`).

## 1. Build and install ccwuji from one commit

1. Record what it replaces: `ccwuji --version` and `shasum -a 256 ~/.local/bin/ccwuji`.
2. Keep the way back: `cp ~/.local/bin/ccwuji $TMPDIR/ccwuji-<old version>`, and note the old version's commit.
3. Make a clean tree at the commit: `git -C <wuji checkout> worktree add --detach $TMPDIR/build-<short> <commit>`.
4. Build it clean there: `cargo build --release --locked -p cli --bin ccwuji` (in `$TMPDIR/build-<short>`).
5. Install: `cp target/release/ccwuji ~/.local/bin/ccwuji`, then `ccwuji --version` names the new build.
6. Do steps 1 to 5 on omega too.
7. Remove the build tree: `git -C <wuji checkout> worktree remove $TMPDIR/build-<short>`.
8. Tell the other Orcs the shared install changed, with the old and new version.

**Way back:** `cp $TMPDIR/ccwuji-<old version> ~/.local/bin/ccwuji` on each machine, or build the old commit by
steps 3 to 5; `ccwuji --version` names the old build again.

## 2. Reset your own zone

Only the zone's own branch moves; an open request or attempt folder of the zone is dropped or joined first.

1. Note the zone's tip: `git rev-parse refs/heads/zone/<zone>`.
2. Leave the zone folder clean: `ccwuji status` in it shows nothing changed or untracked.
3. Restart it: `ccwuji folder restart <zone> --start <commit> --actor <name>` (the start is the origin branch's tip or
   an ancestor of it). Note `kept_ref` and `op_id` from the answer.
4. Check: `git rev-parse refs/heads/zone/<zone>` is the start; `kept_ref` holds the old tip.

**Way back:** `ccwuji log --ref refs/heads/zone/<zone>` gives the last move before the restart; `ccwuji restore <that
op id> refs/heads/zone/<zone>` puts the branch back, and `ccwuji folder refresh <zone folder>` brings the files.

## 3. Publish by hand into a guarded origin

For one hotfix commit whose only parent is the origin branch's tip. Origin hooks are moved aside only when the Creator
is not active; otherwise ask Dan-Creator to do steps 3 to 6.

1. Check the tip: `git rev-list --parents -n 1 <commit>` names exactly one parent, and it equals
   `git -C <origin> rev-parse refs/heads/<branch>`.
2. Check the evidence: `ccwuji evidence list <commit>` names no item of the rule's `hotfix` list as still needed.
3. Move the hooks aside, in the origin and in this clone: in each, in the folder `git rev-parse --git-path hooks`
   names, `mv reference-transaction reference-transaction.by-hand` and `mv pre-push pre-push.by-hand`.
4. Push only the intended refs, in one atomic push with a lease on the old tip:
   `git push --atomic --force-with-lease=refs/heads/<branch>:<old tip> <origin> <commit>:refs/heads/<branch>`
   followed by each of the commit's evidence refs that `git for-each-ref refs/wuji/evidence` lists, as `<ref>:<ref>`.
   Then move this clone's branch: `git update-ref refs/heads/<branch> <commit> <old tip>`.
5. Put the hooks back, in both, even when step 4 failed: `mv reference-transaction.by-hand reference-transaction`
   and `mv pre-push.by-hand pre-push`.
6. Check: `git -C <origin> rev-parse refs/heads/<branch>` is the commit; `ccwuji evidence list <commit>` in the
   origin shows the evidence; `ccwuji guard status` in the origin and in this clone says the guard is in place.
7. Bring the zones onto it: `ccwuji after-publish --move <zone>...` in this clone.

**Way back:** before step 4 succeeds, nothing has moved: the push is atomic, so a refused push leaves the origin as it
was; do step 5 and stop. After it succeeds, the origin's history is never rewritten: a bad commit is fixed forward by
the next hotfix, and a bad install goes back by recipe 1's way back. The commit to go back to is the old tip.
