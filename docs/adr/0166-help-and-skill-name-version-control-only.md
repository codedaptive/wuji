# ADR 0166: standalone Wuji, contract C4: help and the skill name version control only

- Date: 2026-12-25
- Decided by: Director-Wuji #26479 ("identify and remove imposed team hierarchy and workflow from behavior and
  terminology"), under Bob's scope through creator #26310. Written by Designer-Wuji while Bob was away.

## What changed in the spec
- **SPEC-cli 07-install-skill.** The skill describes a Wuji folder, its branch and its parent. A request folder is
  one whose parent is its zone's branch. It names no harness, landing script, zone level or work order, and the other
  verbs are "use them only when you were asked to".
- **SPEC-cli 08.** The groups are named by what the verbs do: folder verbs; making folders, publishing and upkeep;
  zone and landing verbs, which leave at the cutover (SPEC-separation); setup. `folder new` and `push` are listed. The
  guard, backup and release-line rows move out of the leaving group. `help operator` becomes the standalone flow
  (init, folder new, save, join, push), and the old flow is kept as `help landing` until removal.
- **SPEC-checkouts.** `folder remove`, `widen` and `narrow` take a checkout; keep, drop, refresh, restart and
  release refuse one by its kind.
- **SPEC-cli 01 and 05.** The owner line for a folder with no record reads `whoever makes Wuji folders in this
  repository`. The folder verbs' heading and snapshot's line name no harness. "Agent verbs" stays as the spec's
  name for the set.

## Not in this contract
README, AI_START_HERE, llms.txt and the reference are the docs seat's, brought in line after the checkout code lands
(SPEC v5.5 section 26). Descriptive text about zone, request and attempt verbs elsewhere in the spec goes with those
verbs at removal (C5).
