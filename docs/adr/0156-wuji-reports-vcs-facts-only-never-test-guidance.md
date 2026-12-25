# ADR 0156: Wuji reports version-control facts only, never test guidance

- Date: 2026-12-25
- Decided by: Bob, relayed by creator #26261 ("Wuji is version control only. It must never decide, recommend,
  require, run or interpret tests for callers. Report repository facts and VCS outcomes only. Jin alone determines
  test impact and selection. Dan orchestrates workflow."). This supersedes earlier retest guidance.
- Written by: Designer-Wuji.

## What changed in the spec
- **SPEC-cli 03.**
  - Joined's next is `nothing to do: the request is on the zone`.
  - Rebased prints the request's move (`rebased: <ref> moved from <old> to <new>, replayed onto the zone`), with
    next `ccwuji join`.
  - A set member's Rebased next is `ccwuji join`.
  - A resolve that leaves its set says `the request has left its set's merge: it stands on the zone tip without its
    partners`, with nothing about tests.
  - A general line: no answer of any verb tells the caller to run, wait for or judge tests.
- **SPEC-cli 02.** status's joined next is `nothing to do: the request is on the zone`.
- **SPEC-join WO-join-2.** The rebase stop names the move and the next step, `ccwuji join`.
- **SPEC-cli 05.** refresh and refresh `--with` are described by what they do to the folder, not by a test run.
- **SPEC-cli 07 (the installed skill).** join's row and the start-to-finish steps carry no test step.
- **SPEC-cli 08 (help).**
  - bisect is "find the first landing where the given command fails".
  - The operator flow uses `<label>` for the publish evidence and "a landing to take out" for back-out.
- **ACCEPT 01.** The flow's expected lines follow.
- **SPEC-cli 06 (landing verbs, Orc #26275).** land's 0 gives next `ccwuji publish --actor <name>, or ccwuji
  back-out --actor <name>`, with no test step. The evidence nexts (EvidenceMissing, OriginUnevidenced, publish-hotfix's,
  `evidence list`) drop "once it is proven" and "once it holds".
- **SPEC-land 06 and 10.** The guard's missing-evidence refusal and OriginUnevidenced's next name the record step
  only, without "once it is proven".

## Why
Wuji is version control. Whether, when and what to test after a join, a rebase or a resolve belongs to the caller:
Jin decides test impact and selection, and Dan runs the workflow. A Wuji answer that says "run the unit tests" or
"wait for the zone's tests" makes Wuji decide for its caller, and it is wrong whenever the caller's selection says
nothing needs to run.

## What did not change
- Every VCS behaviour: what moves, what is refused, every exit code.
- bisect still runs the command the caller gives and reads its exit. The evidence rule still requires the labels
  the caller's config names. Wuji does not interpret either.
- Wuji's own product tests, its Make operation with Jin off, and its test sections in the spec. Nothing new depends
  on Jin or Ting.
