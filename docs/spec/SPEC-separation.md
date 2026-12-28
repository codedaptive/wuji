---
version: v0.2
---
# SPEC separation: standalone Wuji, its callers' cutover, and what leaves (ADR 0161)

Bob's scope (creator #26310) makes Wuji a version-control tool: sparse checkouts, ancestry, saves, conflicts,
immediate-parent merges and remote publication, reporting VCS facts only. Workflow, queues, work-order scope and
when to advance are Dan's, and test selection is Jin's. This file says how Wuji gets there without breaking the
callers that run on it today: Dan, Dan 2.x and codeteam's `codeteam-land`. It changes no verb by itself. Each
contract it names (SPEC-checkouts, C1; SPEC-land 06, C2; SPEC-land 08 and SPEC-checkouts "Publishing a branch",
C3; the C4 and C5 contracts to come) carries its own spec text.

## Who owns what (creator #26645)
- **Wuji owns version control:** checkouts, ancestry, saves, conflicts, joins into the immediate parent,
  publication of a branch, the guard's VCS protections, the op log and undo.
- **Dan owns workflow policy and its execution:** zones as levels, work orders, queues, landing, batches, review,
  evidence and when to advance. Every replacement below that is "the caller's" is Dan's.
- **Ccwkolib** (on minillm) owns work-order state: work orders, their relationships and their verified outcomes. It
  owns no Git types and no sparse checkouts. The Wuji code behind the rows below is reference material for that
  state, to copy from where it helps. It is not a transfer of those verbs' behaviour.

## Three events, kept apart
1. **Standalone delivery.** The checkout model (SPEC-checkouts), the guard's VCS protections (SPEC-land 06, ADR
   0160), remote publication of a branch (C3) and the commands, help and docs for them (C4) are specified and built,
   and ACCEPT 06 passes. They are additions: one binary holds the checkout verbs beside every verb a caller uses
   today, and nothing in "What leaves" below is removed. It ships as the next 1.x.0 only when a release is asked for.
2. **Each caller's cutover.** Each caller moves its own calls from the rows below to their replacements, on its own
   branch, proves them on existing work with the new binary beside its pinned one, and then moves its pin. Until it
   does, its pinned binary (1.3.1 today) runs it unchanged. Callers cut over one at a time and in any order; Wuji
   waits on none of them.
3. **Removal.** One later contract (C5) takes out every row of "What leaves" in one set, with no alias, bridge or
   fallback kept for a caller (ADR 0141). It is cut only after every caller above has cut over, and its date is
   Bob's. The exception is the evidence row: it leaves develop now, ahead of the cutovers (below, ADR 0191).

## Evidence and promotion policy leave develop now (ADR 0191)
Bob, 2026-12-27 (moot bf2263f5, creator #30695): remove workflow policy on the development line, while the
installed binary keeps serving the callers that still use it. Wuji judges no evidence and no promotion rule; that
policy moves to ccwkolib and its callers, and Wuji never interprets a result.

- **What leaves develop, in one set** with no alias, bridge or fallback (ADR 0141):
  - the evidence verbs `ccwuji evidence add` and `ccwuji evidence list`, and land's record_evidence, evidence_for,
    missing_evidence and their types (SPEC-land 10);
  - the evidence rule: config keys `evidence` and `hotfix`, init's options that write them, and the line
    `ccwuji guard status` prints about them;
  - every check of the rule: land's NoRule and EvidenceMissing; publish's NoRule, EvidenceMissing and
    OriginUnevidenced; publish-hotfix's rule and its refusals. land, publish and publish-hotfix then answer their
    moves as if every rule had been met;
  - evidence moving between repositories: publish's and publish-hotfix's pushes carry no evidence ref, a catch-up
    fetches none, nothing writes `refs/wuji/fetched/evidence/` or an evidence ref under `refs/wuji/incoming/`, and
    no `evidence-fetched` op is made. The incoming commit ref that carries the commit itself into a guarded origin on
    this machine (SPEC-land 04, 11) stays with those verbs until removal.
- **"Promotion policy" means that rule.** It is the only rule Wuji judges before a branch advances; promote already
  checks none (SPEC-land 14). The verbs land, publish, publish-hotfix and promote stay on develop as moves of
  branches until removal (event 3), as every other row of "What leaves" does.
- **What stays:** everything under "What stays" below, and the guard's refusal of any move of a ref under
  `refs/wuji/evidence/`. Records already written stay exactly as written and stay readable with git ("Data at
  removal"). No verb writes a new record.
- **The installed path.** Each caller keeps its pinned binary (1.3.1 today) until its own cutover (event 2). No
  build from develop after this change is installed for, or released to, a caller that still calls a verb, key or
  answer listed above.
- **No branch-specific evidence.** The paused branch-specific evidence and receiver work is abandoned and never
  merged: none of its text enters this spec. Rule matching and tests from it, or from SPEC-land 10, that ccwkolib can
  use are handed to ccwkolib as reference before the paused folders are retired. Wuji keeps no copy.
- **Standalone with no evidence.** Every verb runs with no `evidence` key and no evidence ref, and ACCEPT 06 passes
  that way. Sparse checkouts, ancestry, saves, conflicts, the guard's VCS protections, joins into the immediate
  parent and the leased, read-back `ccwuji push` are unchanged.

## What standalone delivery changes for a caller still on today's verbs
These reach a caller as soon as it runs a binary built after them, before any cutover:
- No line or next advises running, waiting for or judging tests (ADR 0156). A JoinError's Display drops its trailing
  `; run ccwuji join`; the advice comes as the next line.
- publish, publish-hotfix and a moving promote refuse a branch checked out in a worktree outside Wuji: exit 3,
  outcome `checked-out`, next `git -C <path> switch --detach, then repeat the same command` (ADR 0157).
- The guard judges no evidence rule and reads no `config.json` (ADR 0160). land, publish and publish-hotfix still
  check their evidence rule, so a caller's landing flow is unchanged.
- join in a checkout refuses a parent checked out outside Wuji, or in a Wuji checkout with unsaved changes (ADR
  0161). Zone and request joins are unchanged.
- save-push calls push_branch in place of push_checkpoint (ADR 0162). Its request answers, lines, JSON and kept refs
  are unchanged. `ccwuji push` is new.

## What stays
The verbs of the scope, in a checkout and, until removal, in today's folders too: status, save, save-push, push
(C3), join, resolve, need, undo, absorb, snapshot; init, with origin, integration and remote
optional; `folder new` and the folder upkeep verbs C4 keeps for a checkout; disk, sweep, log, restore; guard
install and status, guard-hook; backup and restore-backup; install, uninstall, uninit, help, `--version`.
The op log, snapshot refs, folder records of kind `checkout`, and the guard's protections stay.
In detail, for a caller's cutover (ADR 0170):
- **The folder upkeep verbs** that stay are `folder widen`, `folder narrow` and `folder remove`, for a checkout
  (SPEC-checkouts "Upkeep in a checkout") and, until removal, for the folders that take them today.
- **The answer** stays as SPEC-cli 01 gives it: `--actor`, the exit code, and with `--json` one object {verb, ok,
  outcome, next, ...} with each verb's own keys. A caller reads the exit code, the outcome and the JSON keys. A
  printed line's wording is not one of them, and a release may change it.
- **The waits and init's keys stay:** `WUJI_FOLDERS_WAIT_SECS` and the config's `join_wait_seconds`; init's `--origin`,
  `--remote`, `--root-file` and `--build-dir`. A checkout's cone takes the root files. A checkout has no build-output
  share (ADR 0163).
- **A checkout's record** is read through `ccwuji status --json` (`branch`, `parent`, `base`, `parent_tip`,
  `commits_above_base`, `parent_moved`), not from Wuji's files.
- **join never makes a merge commit.** "Immediate-parent merges" above means joining into the parent: the parent
  fast-forwards to the checkout's tip, or the checkout's own commits are replayed onto the parent's tip first
  (SPEC-checkouts "join in a checkout").
- **The guard** keeps its VCS protections until removal. Which branches guard.json names once the `integration` key
  leaves is C5's to say.

## What leaves, and what replaces it for a caller
Each row leaves at removal (event 3). "The caller" is Dan, Dan 2.x or codeteam-land: a replacement in the caller's
own workflow is the caller's to build, with git or its own tools.

| Leaves | Why (Bob's scope) | Replacement |
|---|---|---|
| `zone/<zone>` branches as a level Wuji names; `zone set`; `folder zone`, `folder restart` | Wuji knows one relation, a checkout's parent; levels are workflow | a branch the caller names, and a checkout with `--parent` that branch (SPEC-checkouts) |
| request folders: `folder request`, `req/<zone>/<order>` branches, the request record kind | work orders are Dan's | `ccwuji folder new <path> --parent <branch> --branch <name> --paths ...` |
| attempt folders: `folder attempts`, their branches and record kind | queue and retry policy is Dan's | checkouts the caller makes and removes |
| partners: `--with`, `folder release`, partner sets | independent edits sharing dependencies land in either order (ACCEPT 06) | none needed: each checkout joins its parent on its own |
| zone replay and after-publish | no recursive advancement | each checkout's own next join rebases it onto its parent |
| `overlap <zone>` | overlap is a later one-shot read-only query, not current work | none until that query is specified |
| integration as a branch Wuji names; squash, withdraw, would-merge, rereview, land (with `--resolution`), commit-files, back-out; the landing state; `refs/wuji/squash/`, `refs/wuji/request-squash/` | landing, batches and review are workflow | the caller's flow; a checkout whose parent is the caller's integration branch joins it |
| publish, publish-hotfix, promote | publication without batches or evidence is C3's | `ccwuji push <branch>`: a leased, fast-forward-only push read back (ADR 0162) |
| publish's local move of the origin branch, and publish with the push off (`--no-push`) | a move of a branch the caller names is a join into it | a checkout whose parent is that branch joins it (a fast-forward, or a replay first), and `ccwuji push <branch>` when the remote should have it. push never moves a local ref (ADR 0170) |
| `folder refresh` (with or without `--with`), `folder keep`, `folder drop` | each acts on a zone, an attempt or partners | none needed: a checkout's cone is set by `need`, `widen` and `narrow`, and a given-up checkout is removed with `folder remove` (ADR 0170) |
| the trailers `Wuji-Change-Id`, `Wuji-Request`, `Wuji-Zone` and `Wuji-Squash-Of`, written by save in a request or attempt folder, squash, squash part, squash request and commit-files; the land subject `land <id> (<zone>)` and its request form | they name requests, zones and landings, which are workflow; change IDs keyed by a request are work-order identity | the caller's own records, or trailers in commits the caller writes. A checkout's save writes no Wuji trailer (SPEC-checkouts, ADR 0170) |
| status's zone-folder answer: a paused zone replay (`paused` {commit, onto, files}) | zone replay leaves | none; a paused join in a checkout stays, and status reports it |
| `stats`: the needs report per zone (`--zone`, needs, gaps, the paths needed most) | it counts request folders' need lines, and a checkout's need writes none | none; the tokens-saved section of `stats` stays (ADR 0170) |
| evidence add and list, the evidence rule (config `evidence`, `hotfix`), `refs/wuji/evidence/` written by Wuji, `refs/wuji/fetched/`, `refs/wuji/incoming/` (leaves develop now, ahead of the cutovers: ADR 0191) | evidence is external policy (ADR 0160) | the caller's records, judged by ccwkolib |
| the kept work of a given-up folder: `folder drop`, `folder remove --drop` and `--force` of a request or zone folder, and `folder restart`, each writing `refs/wuji/dropped/<zone>/<request>/<op id>/` or `refs/wuji/dropped/zone/<zone>/<op id>/` (SPEC-cli 05, ADR 0071) | the key is a zone and a request, and giving up a request is workflow | the caller keeps a given-up folder's tips itself, at its own folder-remove time, under a ref namespace of its own outside `refs/wuji/`, which `uninit` deletes whole (SPEC-cli 09). Refs already written stay readable (below) |
| bisect | judging a landing by a command's result is test work, Jin's | the caller's |
| add-release, releases | undecided: release lines from a policy file may be policy | none yet: they stay in Wuji until Bob rules (ADR 0161) |
| config keys `zones` and `integration` | levels and landing are workflow | none; `remote` stays for publication |

## Data at removal
Removal deletes and rewrites nothing an earlier Wuji wrote (ADR 0141: no data deletion is authorized):
- `zone/*` and `req/*` branches, and the refs under `refs/wuji/` that the removed verbs wrote, stay as plain git refs.
  No verb reads or moves them. The guard still refuses any move of a ref under `refs/wuji/evidence/`, so a record
  stands as written. A ref under `refs/wuji/dropped/` stays where it is, readable with git (`git for-each-ref
  refs/wuji/dropped/`), and goes only when asked by name with `ccwuji sweep --ref`, as today (ADR 0071), or with
  `uninit`, after uninit's warning names it (SPEC-cli 09). `uninit` still clears what Wuji made, as SPEC-cli 09 says.
- The files the removed verbs wrote under `<git-common-dir>/wuji/` (the landing state, squash records, a zone's
  replay state) stay as written. No verb reads them after removal, and their format was never a caller's contract:
  a caller keeps its own record of what it needs, from the verbs' JSON answers before cutover (ADR 0170). `uninit`
  still removes `<git-common-dir>/wuji/` (SPEC-cli 09).
- A caller's own refs outside `refs/wuji/` and Wuji's branches (such as `refs/archive/`), its own config keys
  (such as `hook.codeteam-land.*`) and its own files elsewhere under the git dir are read, rewritten or deleted by
  no verb and not by `uninit` (SPEC-checkouts "Safety in an existing repository", SPEC-cli 09). The guard refuses
  moves only of the branches guard.json names and of refs under `refs/wuji/evidence/` (SPEC-land 06).
- A folder whose record is of a removed kind (zone, request, attempt) keeps its files, its branch and its commits.
  C5 says how the verbs answer it, adding no reader of the old kinds beyond that answer (ADR 0141).

## Who answers callers
Orc-Wuji takes each caller's inventory and cutover questions and answers them from this file and the contracts it
names. A row a caller needs that this file does not cover is a question for the designer, with the caller's call site.
