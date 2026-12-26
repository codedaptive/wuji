// codechi:test zut

use super::skill_text;

#[test]
fn skill_matches_specification() {
    assert_eq!(skill_text(), r#"---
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
"#);
}
