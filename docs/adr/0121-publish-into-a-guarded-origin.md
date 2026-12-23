# 0121: a publish from a clone into a guarded origin is written in the origin, its rule judged first

- Date: 2026-12-22
- Decided by: Bob (Q-publish-guarded-origin: "YES", relayed by creator #18250), on Orc-Wuji's
  recommendation (#18052) after Dan's publish into his guarded origin failed and left it dirty (creator #18047).
- Spec changed:
  - SPEC-land 04: a new bullet, "Step 1 into a guarded origin on this machine". PublishError's PushRefused now
    carries the hotfix's Push or Guard refusal. There is a new across-kits test.
  - SPEC-land 11: a new bullet, "The origin's rule first". The rule is judged before any push, not before the
    origin's op, and the hotfix test now says nothing is written.
  - SPEC-land 10: the push exception covers publish.
  - SPEC-cli 06: publish answers PushRefused (exit 3) and a held origin `land` (exit 4). A failed git names that git
    and its stderr.

## Why
- **The case.** `ccwuji publish` from a clone whose origin is a guarded Wuji repository on this machine meets what
  the hotfix met (ADR 0106). The origin's guard refuses the clone's atomic push on both the branch and the evidence
  refs. Today that refusal reaches the user as the bare "git failed while reading or pushing to the remote".
- **ADR 0106 left publish out of scope and put it on Bob's review list. He said yes.** Publish now takes the
  hotfix's in-origin step: incoming refs, then the origin's own `evidence-fetched` ops, then one protected op that
  moves the origin's branch, then the incoming refs are cleared. It reaches only a repository Wuji can open: a path
  or a `file://` URL. A guarded remote over ssh or https still refuses, and that refusal is now PushRefused, no
  longer a bare git failure.
- **The rule is judged before any push** (Bob's words: "judge the origin's rule before any push, so a refusal
  leaves the origin untouched").
  - The hotfix used to judge the origin's rule inside the origin, after the incoming push and after the records had
    been created. A refusal therefore left records and an `incoming-cleared` op behind.
  - Now the origin's rule is read first and judged over the records the push will carry plus the records the origin
    already holds. A gap is answered before any intent is opened, so neither repository is written.
  - The guard still judges the op itself. Only a rule changed in the origin between the read and the op can still
    refuse there.
  - The hotfix changes too, so both verbs share one step.
- **A commit level in publish's incoming layout.** Publish carries the records of the batch tip and of each member
  squash, so they arrive at `refs/wuji/incoming/<new>/evidence/<commit>/<name>`. The hotfix carries only its own
  commit's records and keeps `.../evidence/<name>`, as built.
- **Only the origin's publish rule is judged.** The member squashes' `land` names are judged by the clone's rule, as
  before. The origin's guard judges only the move of its branch.

## Settled after Kong's review of the wave-2 set (#18419, Orc #18420)
- **Kong (8):** SPEC-land 11 still let a guard refusal inside the origin leave step 1's records behind, against
  Bob's "a refusal leaves the origin untouched". The rule was read with no lock held, so the origin could change
  before the op.
- **Now the origin's `land` is taken first** (after its recover) and held through all of step 1. The rule is judged
  under it, then the incoming push and the ops run under the same lock. A gap Wuji judges releases the lock, with
  nothing pushed, no intent opened and nothing written. A held lock on a first run likewise leaves nothing open.
- **The one case left.** No config write takes `land`: init takes no lock, and zone set takes `folders`. So a
  config.json rewritten while step 1 holds the lock can still make the guard refuse the branch's op. The incoming
  refs are then cleared, and the records already made stand. The guard lets no one delete an evidence ref, and each
  record is true. This is the only refusal that leaves anything in the origin.
- **SPEC-land 04 and 11** say this; the cli answers in SPEC-cli 06 are unchanged.
- Kong's (9), on the same set, is unrelated: SPEC-layers' deep-test lines now read the same at both places.

## Not chosen
- **Leaving publish unsupported** (option b). Teams would have to publish from the origin itself, and a clone's
  publish would keep failing with the bare git text and leave a dirty origin behind.
- **Judging inside the origin only, as the hotfix did.** A refusal would leave records and ops in the origin, which
  Bob's answer rules out.
