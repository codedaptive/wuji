# 0140: every policy refusal has a configurable override

- Date: 2026-12-24
- Decided by: Bob, through creator and Director-Wuji: every rule a Code Chi tool imposes that blocks an action needs a
  configurable override. Keep the defaults unchanged. Document the default, setting, scope and effect. Name the
  setting in the refusal's output. Test both modes. No blanket bypass and no new milestone. Designer-Wuji wrote it
  into Wuji's spec while Bob was away; the split between policy and operational refusals is the designer's reading
  of his words, and it is on Bob's review list.
- Spec changed: SPEC-cli 01 gains "Overrides for Wuji's own rules": the two kinds of refusal; an override for every
  policy refusal, with its default, setting, scope and effect written beside the rule; the refusal naming its
  setting; both modes tested; no blanket bypass; and existing rules converted in the order Bob sets.

## Why
- **A tool's own rule should not stop a team that has a good reason to act otherwise.** A real case was Dan's publish
  to develop-1.x: it met a receiver's repository-wide publish rule, and nothing short of a code change could let a
  sound publish through.
- **Defaults unchanged.** A repository that sets nothing sees today's behaviour, so the change is safe to make rule
  by rule.
- **Named in the refusal.** A user who meets a policy refusal learns, in the same answer, the one setting that would
  allow it and what that setting covers.
- **Policy, not operational.** An override that let a stale lease, a conflict or a missing commit through would lose
  work or corrupt history. Bob asked for policy failures to be kept apart from operational ones, and only policy
  refusals take an override.

## Not chosen
- **One switch that turns Wuji's checks off.** Bob ruled out a blanket bypass.
- **Converting every existing rule now.** Bob asked for the existing blockers to be flagged for prioritisation, not
  for a new milestone. They keep their current behaviour until their turn comes.
