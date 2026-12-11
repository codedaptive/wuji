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
