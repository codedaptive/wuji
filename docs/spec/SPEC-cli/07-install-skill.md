# WO-cli-install: the skill text (SPEC-cli 07 item 5)

The skill names the verbs a folder's own work uses, one line each. The other verbs are named only as not the
folder's own; `ccwuji help` (08-help.md) lists them all. Its words describe version control only: a folder, its
branch and its parent. They name no team role and no workflow stage (standalone Wuji, contract C4, ADR 0166). A
request folder is described as what it is to Wuji, a folder whose parent is its zone's branch.

The file below is what `ccwuji install --mode skill` writes as `SKILL.md`, compiled into the binary.
- Every `ccwuji` in a command is the command name, which is the binary's one name (01 "Names").
- The last bullet under "Rules" names `ccwuji help`. WO-cli-help is in the same build, so keep it.
- The words are fixed. The lane changes them only to make them true of the binary, and says so in its hand-back.

```markdown
---
name: ccwuji
description: Wuji (ccwuji) is version control on plain git for sparse checkouts and their parent branches. Use it when you work in a Wuji folder (ccwuji status names its branch and parent), or when told to save, join or resolve your work with ccwuji.
---

# Wuji: the verbs for your folder

You work in a Wuji folder: a git worktree on a branch of its own, sparse to the paths it needs, made from one
parent branch. (In a request folder the parent is its zone's branch.) Wuji saves, joins and resolves your work. You
never type a git write command (commit, merge, rebase, reset, checkout, switch, push, pull, stash, branch, tag,
update-ref). Reading with git (status, diff, log, show) is fine.

Every ccwuji command prints where things stand, and its last line is `next:`, the one step to take. When unsure, run
`ccwuji status` and do what its `next:` says.

| Verb | What it does |
|---|---|
| `ccwuji status` | Where you are: your branch, its parent, what you changed, whether the parent moved, anything conflicted, and the next step |
| `ccwuji save "<sentence>"` | Keeps your work as a commit. The sentence is one line saying what the work does. No staging, no branch names |
| `ccwuji save-push ["<sentence>"]` | Pushes your branch to the checkpoint remote and checks the remote holds it. With a sentence it saves first, as `ccwuji save` does; with none it pushes what is already saved and lists what is not. Any answer but exit 0 means the remote does not have it yet; your commits stay here, and its `next:` says what to do |
| `ccwuji join` | Joins your work into the parent branch. If the parent moved, your work is rebased onto it first, and `ccwuji join` again joins it |
| `ccwuji resolve` | Writes the conflicted files into your folder with markers. Fix them, then run it again |
| `ccwuji need <path>...` | Adds paths to your folder when the work needs files outside it, all in one call |
| `ccwuji undo` | Takes back your own last step, in your own folder only |
| `ccwuji absorb` | Folds your unsaved fixes into your saved commits that last touched those lines. What it cannot place stays unsaved, named; `ccwuji save` keeps it |

## A change, start to finish

1. `ccwuji status`.
2. Make your change, then `ccwuji save "<what it does>"`.
3. `ccwuji join`.
   - Joined: your work is on the parent branch.
   - Rebased: your work now sits on the parent's new tip; `ccwuji join` again.
   - Conflicted: `ccwuji join` lists the files and leaves your folder as it was. Run `ccwuji resolve`: it writes each
     conflicted file into your folder with markers (`<<<<<<<`, `=======`, `>>>>>>>`). Fix each file and remove
     every marker, then run `ccwuji resolve` again. It rebases your work and says `next: ccwuji join`.
   - Checked out: the parent is checked out in another folder, so moving it would leave that folder behind. The
     answer names the folder and what to do there.

## Rules

- The verbs above are your folder's own. The others (`ccwuji folder`, `ccwuji push` and the rest) make, move or
  publish folders and branches; use them only when you were asked to.
- Unsaved work is never a problem: `ccwuji join` saves it first.
- Every ccwuji command can be repeated safely. A refusal says why, whose the thing is, and what to do.
- `ccwuji help` lists every verb; `ccwuji <verb> --help` shows one verb's usage.
```
