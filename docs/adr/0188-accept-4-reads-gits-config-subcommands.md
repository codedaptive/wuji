# 0188: ACCEPT-4 reads git's config subcommands by name

- Date: 2026-12-26
- Decided by: Designer-Wuji under RD-away, on Orc-Wuji's recommendation (#29830). For Bob's review.
- Spec changed: ACCEPT/04-agent.md check 3 (the read list).

## Why
- **ADR 0187's one-name rule caught a write.** It made `config <name>` with one positional a read. Since git 2.46,
  config's first positional may be a subcommand, and `git config edit` has one positional: under 0187 alone it
  counted as a read, though it opens the config file for writing.
- **And missed two reads.** `git config get <name>` and `git config list` are git's subcommand spellings of
  `--get` and `--list`; check 3 counted them as writes.
- **The rule.** When config's first positional is one of git's config subcommands, it names the form, never a
  name: get and list read; set, unset, rename-section, remove-section and edit write. Otherwise the flag forms and
  0187's one-name get apply as before. `get` keeps its reading options `--all` and `--regexp` (the subcommand
  spellings of `--get-all` and `--get-regexp`); every form allows only scope options, `--includes`, `-z` or
  `--null` beside it.
- **Nothing waits on it.** The failing call in Nagatha #29798 was `config user.name`, which 0187 already reads; this
  closes the gap Kong's review of cli wlvslptn found.
