# ADR 0179: a gone folder has its own outcome

- Date: 2026-12-25
- Decided by: Designer-Wuji while Bob was away, on creator #27859 (Dan Land, vmn#147: Dan's status retry matches the
  literal text `no folder at`).

## What changed in the spec
- **SPEC-gitio "A folder that is not there".** `GitError::is_no_folder() -> Option<&Path>` names the folder of
  gitio's no-folder refusal. cli asks it and never reads the text, as it asks `is_unavailable()`.
- **SPEC-cli 01 "Folder context".**
  - A verb whose own folder is gone while it runs answers exit 3, outcome `folder-gone`, with JSON `folder`. This
    covers status, which takes no lock and so never meets RemovedMeanwhile.
  - RemovedMeanwhile, the same fact found under the folder lock, now answers outcome `folder-gone` too, not
    `refused`.

## Why
A gone folder reached a caller only as a git failure (exit 5, outcome `failed`) whose reason held gitio's words.
A caller that must tell "the folder is gone" from "git failed" had nothing to read but those words. Dan did that,
and any rewording would break Dan without notice. An outcome word is the stable field the JSON already has for
telling answers apart (SPEC-cli 01 "Output"). One word for both ways of finding the folder gone gives a caller one
thing to check.

## Not chosen
- A new JSON field beside `outcome` (such as `folder_gone: true`). `outcome` already names what kind of answer
  this is, and a second field would say the same thing twice.
- Keeping `refused` for RemovedMeanwhile. Then a caller would need both the outcome and the line's words to tell a
  gone folder from any other refusal, which is the text-matching this removes.
