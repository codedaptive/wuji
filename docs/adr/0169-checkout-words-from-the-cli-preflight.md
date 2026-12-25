# ADR 0169: the checkout's words from cli's preflight

- Date: 2026-12-25
- Decided by: Orc-Wuji chose these (#26801) from cli's WO-cli-checkout preflight (AMBER A2 to A8, RED R2 and R3).
  Designer-Wuji wrote them into the spec while Bob was away, under ADR 0158.

## What changed in the spec
- **SPEC-checkouts.** The next of CheckoutFolder's refusal is `widen, narrow or remove it, or run its own verbs`.
- **SPEC-checkouts, `folder new`.** A `--branch` or `--parent` that is not a valid branch name is a usage error:
  exit 2, `<name> is not a valid branch name`. It no longer sits in the exit 3 refusal list.
- **SPEC-checkouts, agent verbs.**
  - status gives one line per ancestry fact and no next. Its JSON keys are `branch`, `parent`, `base`,
    `parent_tip`, `commits_above_base` and `parent_moved`.
  - `--with` in a checkout is refused with `a checkout has no partners; --with is not a checkout verb`.
  - disk and sweep list a checkout with the line `<path> is a checkout of <parent> on <branch>`.
- **SPEC-checkouts, the parent's followers.**
  - A save in a folder left behind its branch refuses with outcome `left-behind`.
  - The owner of the attached-parent refusal is `whoever works in <path>`, as publish's checked-out answer gives.
- **SPEC-checkouts "Orders", ACCEPT 00.** The optional config keys move to their own order, WO-cli-config-optional,
  out of WO-cli-checkout. ACCEPT-6 needs WO-cli-checkout, WO-cli-config-optional and WO-cli-push. Case 6 runs
  `ccwuji push`.

## Why
- The spec named the facts but not the words. cli asked for the words before it codes.
- A malformed name is an argument error. The exit table gives usage exit 2 for that, not exit 3.
- Making the config keys optional touches every reader of the three keys in cli and verbs, far more than
  WO-cli-checkout names. So it is its own order.
- ACCEPT 00 listed only WO-cli-checkout for ACCEPT-6, so it disagreed with the Orders table.
