# 0128: ccwuji save-push puts the request branch on the remote

- Date: 2026-12-23
- Decided by: Bob, relayed by creator: approved for building now, with the name `ccwuji save-push`. Bare `ccwuji save`
  stays local. creator's follow-up, the same day, asked for:
  - a separate `checkpoint_remote`, because the origin can be local;
  - a missing remote that is never a success;
  - request branches only;
  - remote refs kept until a clean-up is decided;
  - both histories kept after a rebase, never overwriting remote changes;
  - the first push from a clean cut covered.

  The spec lines are Designer-Wuji's, written while Bob was away (RD-away), on Orc-Wuji's requests. Orc proposed
  the kept-ref push for a rewritten branch and asked for gitio's readings of an unreachable remote and a local
  pre-push refusal. On Bob's review list.
- Spec changed:
  - SPEC-cli 01 "Config": an optional `checkpoint_remote`, written by `ccwuji init --checkpoint-remote <name>`. It is
    separate from `remote`.
  - SPEC-cli 02 "ccwuji save-push ["<sentence>" [--path <path>...]]", a new agent verb, for request folders only.
    Its words and JSON are the ones Dan's ADR 0196 section 32 binds to:
    - Refused before anything runs in an attempt folder (exit 3), and with no `checkpoint_remote` (exit 2,
      `no-remote`).
    - With a sentence it runs save unchanged first. With none it commits nothing: it pushes the branch tip as it
      is and lists the unsaved paths.
    - Then it calls land push_checkpoint with the request branch and the tip.
    - Exit 0 only when the remote holds the tip, read back after the push: `pushed` or `already-pushed`.
    - Exit 5 for `remote-unreachable`, `push-failed` and `check-mismatch`.
    - Exit 3 for `remote-diverged`, and `push-refused` (the remote's refusal or a local pre-push hook's).
    - A commit the save step made always stands. A repeat is `ccwuji save-push` with no sentence.
    - JSON fields after verb, ok, outcome and next: save's own when a sentence was given, then saved, commit,
      remote, ref, remote_commit, unsaved, kept and reason, with examples.
  - SPEC-land 08 "push_checkpoint":
    - It settles any open save-push intent, then reads the remote's id R for the branch.
    - When R equals the tip, it is already there.
    - When R is absent, or an ancestor of the tip, it pushes the branch with a lease.
    - When R is this request's last verified checkpoint, which a replay rewrote, one atomic push moves the branch
      with lease At(R) and creates `refs/wuji/checkpoints/<zone>/<request>/<R>` at R with lease Absent. The last
      verified checkpoint is the newest done `save-push` record in the op log for this ref on this remote.
    - Anything else is Diverged, and nothing is pushed.
    - The push runs inside a `save-push` remote intent, closed from a second read.
  - SPEC-gitio "Reading a remote's failure", and SPEC-api's GitError list: `GitError::is_unreachable` and
    `GitError::is_pre_push_refusal`, read from git's exit code and words. The answer types of push_labelled and
    ls_remote do not change.
  - SPEC-cli 01 lists save-push among the agent verbs. 08 help and the skill's table (07) carry its line.

## Why
- **The verb says it pushes.** Bob's words, relayed: the command itself must make the remote push obvious,
  whatever version control sits under it. So the push has its own verb, and Dan's lifecycle checkpoints and an
  agent's own checkpoints both call it. There is one push path.
- **A key of its own.** `remote` is where publish puts the origin branch, and it may be a local origin with no copy
  off the machine. A checkpoint is for a remote that survives the machine, so it gets its own key. Unset, save-push
  refuses before saving, since a missing remote can never be a success. `ccwuji save` still keeps the work locally.
- **Both histories kept, nothing overwritten.** A join or resolve that replays the request's commits leaves a tip
  that no longer contains the last checkpoint. A push that refused anything but a fast-forward would refuse every
  checkpoint after a rebase. A plain lease would replace the old checkpoint on the remote. Instead, when the remote's
  id is this request's last verified checkpoint, one atomic push moves the branch and keeps the old id at a ref
  named by it. creator asked that the lease use only that checkpoint: an older checkpoint, or a tip the branch held
  but never verified on this remote, is Diverged too, so nothing else on the remote is ever replaced. The lease
  At(R) means a remote someone else changed meanwhile refuses the whole push. The op log's done `save-push` records
  already say which id was last verified, so no new store is needed. Naming the kept ref by its id makes a repeat
  find it, with no counter to keep.
- **Dan's contract.** Dan's ADR 0196 section 32 calls save-push with an optional sentence and reads fixed outcome
  names and flat fields. Wuji takes those names and fields as they are, so the two tools need no adapter between
  them. With no sentence, save-push pushes what is already saved and never commits the rest. That is also the
  repeat after a failed push, and the first push of a freshly cut folder.
- **One outcome for both refusals.** Dan reads `push-refused` for the remote's refusal and a local pre-push hook's
  alike. The plain lines and owners still differ, since the two have different fixes.
- **Readings, not new answer types.** git writes no per-ref line when it cannot reach a remote or a local pre-push
  hook stops it, so gitio has only the error. Reading it, as is_identity_unknown already does, adds no change to
  push_labelled's and ls_remote's answers, which backup, publish and promote depend on. A local pre-push refusal
  is kept apart from Refused(Hook), which is the remote's hook: the two have different owners and fixes. The words
  were checked against git 2.54.0 in throwaway repositories.
- **land holds the decision.** cli holds no version-control logic (SPEC-cli index). backup, publish and promote
  push from land through the same remote intents, so push_checkpoint sits beside backup (house rule 1).
- **No local-only success.** Bob: success means the remote is verified. So exit 0 needs the read-back.
- **The retry.** save already writes nothing when the folder equals HEAD, so a repeat reaches the push with the
  same tip, and a freshly cut folder's first save-push pushes the branch as cut.

## Not chosen
- **Pushing from bare `ccwuji save`.** Bob ruled the name: save stays local.
- **The config's `remote`.** It may be a local origin.
- **A plain push with no lease.** It refuses every checkpoint after a rebase.
- **A lease alone after a rebase.** It replaces the old checkpoint, and that history is lost from the remote.
- **A forced push.** It overwrites whatever is on the remote, someone else's work included.
- **A numbered kept ref (`.../<n>`).** A repeat would need a counter read from the remote. A ref named by the id it
  keeps is found as it is.
- **A new record of the last verified checkpoint.** The op log's done `save-push` records already hold it, and
  the lease covers a remote that moved since the read.
- **Any id the branch once held as the lease.** It could replace an older checkpoint someone restored on the
  remote. Only the last verified one is replaced.
- **Typed kinds from ccvcslib first.** ccvcslib 1.0.7 returns one generic failure, with git's exit code and error
  text, for every remote it cannot reach. gitio reads that text, as is_identity_unknown already does, so the work
  need not wait for a ccvcslib release. A typed kind from ccvcslib can later replace the reading without changing
  any outcome.
- **New PushOutcome or ls_remote answer types.** They would change every caller's answers for two cases that only
  save-push words differently.
- **Pushing try branches from attempt folders.** Request branches only. An attempt's kept work reaches the request
  branch through keep.
- **Deleting remote branches or kept refs when the request ends.** They are kept until a clean-up is decided.

## Amendment, 2026-12-23: the contract pin and the hosted proof
- **The pin.** creator pinned the contract above, as written at zone/orc 7b222596d, as the final one: Dan's
  owners acknowledged that exact text. Two restores of an earlier form were made the same day from crossed messages,
  and both are withdrawn. The text at the zone's tip equals 7b222596d's, and the verb's contract does not change
  again without Bob.
- **The hosted proof** (Bob approved it, relayed by creator; SPEC-cli 02 "Hosted proof"). Before rollout, the ZIT
  cases run against a private `<owner>/wuji-checkpoint-test` repository. The owner comes from the fork under
  test's own origin URL, or from `WUJI_CHECKPOINT_TEST_OWNER` for a clone with no hosted origin, and there is never
  a fallback owner. The target is checked to be that separate private repository, reachable, before any write.
  Otherwise the proof answers not run and claims no pass. It uses the machine's own credentials, only when asked by
  hand, and is kept apart from any production `checkpoint_remote`. Why: a local bare remote cannot show how the
  real host takes an atomic push that creates a ref outside `refs/heads`, or how it refuses a lease. And a proof
  that could pick another owner's repository could write where nobody asked it to.

## Amendment, 2026-12-23: edges the builders met (no contract change)
On the land lead's and Kong's questions, while WO-land-8c was built. No outcome name or JSON field changes.
- **`reason` for remote-unreachable** is git's whole stderr, trimmed of its last line break. The plain line shows
  its first line. For a one-line stderr, as the pinned failure example shows, the two are equal.
- **remote-diverged** gets two more wordings, under the same outcome, exit code and JSON:
  - The remote's ref was deleted between the read and the push: no remote id. The repeat pushes with lease Absent.
  - The remote holds the last verified checkpoint, but this repository no longer has that commit, so it cannot be
    kept. land answers Diverged with `missing_here`, and nothing is pushed. Fetching the commit back to keep it was
    not chosen: it adds a local ref namespace for a case only a pruned repository meets.
- **A failed intent close after a verified push** still answers Pushed: the remote holds the tip. The next run's
  settle closes the intent before it reads the last verified checkpoint.
- **A refname that is not a request branch** is Failed, with nothing read or pushed. Only a fault reaches it.

## Amendment, 2026-12-23: how the hosted proof reads its target (test routing only)
- Decided by: Designer-Wuji, while Bob was away (RD-away), on the land lead's three questions from WO-land-8c-hosted
  and Orc-Wuji's note on ssh prompts. On Bob's review list.
- Spec changed (SPEC-cli 02 "Hosted proof"):
  - The origin URL is read as git reads it. On Unix, `d:/dir/wuji` names the ssh alias `d`. On Windows, a drive
    letter is a local path.
  - An SSH-form host must resolve to github.com through `ssh -G`.
  - HTTPS keeps the origin's `user@`. A URL holding a password is not run.
  - git runs with `GIT_TERMINAL_PROMPT=0` and no input. No ssh option is added, so a prompt from ssh itself goes to
    the terminal the run was started from.
- Why:
  - **Git's reading, not a second one.** A proof that read the URL differently from git could check one host and
    push to another.
  - **The same form, but no secret.** The spec already says "in the same form", and a user name is not a credential:
    the machine's credential helper chooses the account from it. Dropping it, as built, could reach the target as
    another account. A password in the URL is a token, and the proof never passes or stores one. Copying it into the
    throwaway repository's config would do both.
  - **No BatchMode.** `ssh -o BatchMode=yes` would make an ssh prompt fail at once. But git passes it only through
    `GIT_SSH_COMMAND` or `core.sshCommand`, and setting either replaces the machine's own. That changes the
    setup the spec says is used as is. The proof runs only when a person asks for it by hand, and that person sees
    the prompt. A run with no terminal fails at the prompt and answers not run.
