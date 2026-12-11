# 0093: Wuji signs a commit whenever git would

- Date: 2026-12-10
- Decided by: Bob, through creator, required, from the second round of outside reviews. Creator's rule for the
  round: where a README promises less than a real repository needs, the code is fixed, not the README. The
  orchestrator gave the item to the designer, who wrote the spec. Bob is away; the choice to sign every commit,
  not only the published ones, is the designer's and is on his next-review list.
- Spec changed: SPEC-gitio "Signed commits"; SPEC-cli 01 "A commit that could not be signed".

## Why
- **The blocker.** Three of four reviewers named README's line that Wuji's commits are unsigned, whatever
  `commit.gpgsign` says. A repository that requires signed commits on its main branch cannot take Wuji's squashes
  and landing merges.
- **Why the commits were unsigned.** ccvcslib writes every commit with `commit-tree --no-gpg-sign` or `git -c
  commit.gpgsign=false commit`. Wuji never asked for anything else.
- **Every commit, as git would.** A user who sets `commit.gpgSign` expects every commit made in that repository to
  be signed. git applies that setting to `commit-tree` and to `commit` alike, so Wuji asks git to sign as the config
  says and reads no key itself. Signing only the commits that reach the main branch (the squash, the landing merge,
  the hotfix) would need fewer signer calls. But it would be a rule of Wuji's own to explain, and a repository whose
  policy covers every pushed ref, backups included, would still meet unsigned commits.
- **An agent cannot type a passphrase.** The signer runs with no terminal. A key held by gpg-agent or ssh-agent
  signs; one that would prompt fails at once with a named answer and a next step, and nothing moves. The cost of
  signing is one signer call per commit, which an agent's cached key makes fast.
- **Order.** ccvcslib adds the forms first: q54 and q74 without the unsigned flags, and a typed signing failure. It
  is asked directly by the orchestrator. Then gitio, then cli's answer. The verbs need no change: they already call
  commit_tree and commit_with_hooks. It cannot ship in 0.9.5, which carries only the receipts fix; it is planned
  for the first release after ccvcslib's. Until then the README keeps saying Wuji's commits are unsigned.
- **Corrected the same day (spec review).** The first text said git applies `commit.gpgSign` to `commit-tree` and
  `commit` alike. It does not: git 2.56.0's `commit-tree` ignores it and writes an unsigned commit. Only `git
  commit` signs by the setting. So ccvcslib's commit-tree form reads `commit.gpgSign` itself and passes `-S` when it
  is true. A bare `-S` takes `user.signingKey` and `gpg.format` as `git commit` does; the designer checked that with an
  ssh key in a throwaway repository. gitio still reads no key, and the outcome is the same: a commit is signed
  exactly when `git commit` would sign it.
- **Moved into 0.9.5 (2026-12-11).** Bob, through creator, from the third round of outside reviews: honour
  `commit.gpgsign` in 0.9.5 if at all possible. The spec does not change. The order stands: ccvcslib tags its forms,
  then gitio, then cli's answer, and 0.9.5 waits for them, no longer for receipts alone. README says commits are
  unsigned until the release that carries it.
- **Settled with gitio as it planned the build (same day).** The typed failure is read from the `GitError`
  (`GitError::signing_failed()`), not added as a field or an outcome variant. A new field would change about 100
  files across six crates, and gitio's squash could no longer land alone. Reading it from the error is what ADR 0081
  chose for a killed git.
- **As built on v0.7.3 (2026-12-11).** gitio asks question 90 `commit_tree_signed_if_configured` and 91
  `commit_with_hooks_signed_if_configured`. ccvcslib gives a failed signing as an answer, `SigningFailed { output }`,
  not as a failed git, so its GitError has no args and no code, only the stderr signing_failed reads.
