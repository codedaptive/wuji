# 0108: Wuji commits as git would, and init checks the identity first

- Date: 2026-12-17
- Decided by: creator (#15528), on Bob's word that questions go to the Wuji or Dan creator (2026-12-17). It answers
  question W-identity, from Grok Bot's report through creator (#14580).
- Spec changed:
  - SPEC-cli 01: "Who commits", and init's identity check.
  - SPEC-cli 02: save's refusal for want of an identity.
  - SPEC-gitio: "Who commits": the pass-through, `config_setting` and `GitError::is_identity_unknown`.

## Why
- **The case.** With no git identity, `ccwuji init` succeeded, and the first save then failed with git's "Author
  identity unknown". `GIT_AUTHOR_*` and `GIT_COMMITTER_*` did not help: ccvcslib clears inherited git variables, so
  only a git config file worked. The spec did not say whose identity Wuji commits as.
- **Two parts.** Creator picked the refusal at init, which asks nothing new of ccvcslib, together with passing the
  four identity variables through, which needs a ccvcslib change. So Wuji commits as git would: the variables
  first, then the config.
- **Only those four.** Dates and other `GIT_*` variables stay cleared, so a caller's environment cannot change what
  Wuji writes in any other way.
- **The init check ships first.** It counts only the config until the pin passes the variables. So init never
  accepts an identity that a save would then lose.
- **Narrower than git's own rule.** The check reads only the four variables and `user.name` and `user.email`.
  git's own fallbacks (`author.*` and `committer.*` keys, `EMAIL`, a name and address guessed from the system)
  are not counted. That is the ruling as given, and it refuses only where git might also refuse.
