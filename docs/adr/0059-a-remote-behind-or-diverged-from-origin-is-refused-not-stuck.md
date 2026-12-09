# 0059: a remote behind or diverged from the local origin is refused, not stuck

- Date: 2026-12-08
- Decided by: creator #11192 (codeteam-jj's first publish failed), Orc-Wuji's diagnosis (#27545) and
  recommendation (#11193), for release 0.9.3. The forms below are Designer-Wuji's, written while Bob is away.
- Spec changed:
  - SPEC-land 04: a refused push judges the remote's value against the expected one: OriginMoved only when the
    remote contains it; RemoteBehind and RemoteDiverged otherwise, each moving nothing; `catch_up` pushes a
    remote that is behind.
  - SPEC-cli 06: publish's two new refusals and `--catch-up`; a protected ref's refusal printed plainly.

## Why
- **Every team's first push after the switch can hit it.** codeteam-jj's remote main (0154bf4e) was an ancestor
  of its local main (fb55a1d4), because jj-era landings never pushed. The push leased at the local value was
  refused, and publish read that as OriginMoved. It then fast-forwarded the local origin "to the remote", which
  was a rewind, and the op log refused it as Protected. The landing could go neither forward nor back.
- **OriginMoved was written for a remote that moved ahead.** Fetching and fast-forwarding is right only when the
  remote contains the expected commit. Behind and diverged are other cases, and each now has its own answer.
- **Publish never pushes commits nobody chose to push.** A remote behind the local origin may be behind on
  purpose: a gated line whose pushes come from a checker's clone. So publish refuses. Orc's suggested next step,
  a plain `git push`, would be refused by Wuji's own guard, whose pre-push lets the origin branch move only under
  a Wuji intent. So the choice is made in Wuji: `ccwuji publish --catch-up` pushes the unpushed commits with the
  batch, under publish's own intent, leasing at the remote's value. The commits it carries are already on the
  local origin, each moved there under the guard's evidence check.
- **A diverged remote is a person's call.** Wuji moves origin only forward and never force-pushes, so it names
  both commits and moves nothing.
- **The Protected refusal said nothing useful.** cli printed every op-log refusal but git's as "the op log could
  not be read or written", which hid the cause here. A protected ref's refusal now names the ref, who protects
  it and the move it refused.
