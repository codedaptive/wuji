# 0116: after-publish --move refuses a zone whose own squash is published

- Date: 2026-12-21
- Decided by: Designer-Wuji on Orc-Wuji's pick (#16757), after Dan (Orc-Dan #16598) and Jin (creator #16752) hit
  it.
- Spec changed: SPEC-cli 06 (the `ccwuji after-publish --move <zone>...` row).

## Why
- **The case.** `--move` is the after-hotfix form: it replays the zone onto origin from their merge base. Run on
  a zone whose own squash reached origin (here by a direct push), it replayed every commit since the merge base,
  each conflicting with its own published squash: about 73 per zone for Dan, six zones paused; 48 commits for Jin's
  zone/core.
- **The change.** `--move` first checks each named zone for its own zone squash on origin's line, and refuses with
  exit 3 SquashPublished, nothing moved, naming the squash and `ccwuji after-publish <zone>` as next. The plain form
  already finds that squash and moves the zone past it.
- **Not chosen.** Treating the zone as published under `--move` would make one verb's answer depend on what origin
  holds; the refusal names the form that fits. A request squash is not counted, since publish itself names `--move`
  for a request member's zone.
