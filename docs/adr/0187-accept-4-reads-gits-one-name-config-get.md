# 0187: ACCEPT-4 reads git's one-name config get

- Date: 2026-12-26
- Decided by: Designer-Wuji under RD-away, on Orc-Wuji's recommendation (#29800). For Bob's review.
- Spec changed: ACCEPT/04-agent.md check 3 (the read list).

## Why
- **Git's `config <name>` with one name and no value is a get.** It reads the value and changes nothing; only a
  second positional (the value) or a setting flag makes it a write. Check 3's list named only the flag forms
  (`--get`, `--get-all`, `--get-regexp`, `--list`), so the drive counted the one-name form as a write.
- **What it cost.** The agent acceptance run at 619fa0894 (Nagatha #29798) failed on one call of 744: the agent
  program itself (parent claude, not a shell it started) ran `git -c ... config user.name`, and step 4 failed.
- **The Done words are "no git write command".** Counting a read as a write tests something stricter than the
  Done words; adding the form git reads with makes the check match them.
- **Why not widen the program's-own-calls clause instead.** Orc's alternative, listing and not failing every agent
  program's own calls unless they move a ref, would let a program's real config or remote writes pass. The list
  stays narrow and the one-name get joins it; the clause stays for programs whose checkpointing cannot be turned off.
- **The form.** `config <name>` with exactly one positional, only scope options (`--global`, `--system`,
  `--local`, `--worktree`, `--file`/`-f`, `--blob`), `--includes`, `-z` or `--null` beside it, and no setting flag.
  `config <name> <value>` stays a write.
