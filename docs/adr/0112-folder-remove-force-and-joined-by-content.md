# 0112: folder remove --force, and a request joined by content

- Date: 2026-12-18
- Decided by: Bob, REQUIRED, through creator #16010 and #16011 (house rule 3 fast fix). The wording is
  Designer-Wuji's.
- Spec changed: SPEC-cli 05, the `folder remove` row (joined by content) and a new `folder remove --force` row.

## Why
- **The case.** Plain remove refused finished request folders whose branch is not contained in the zone: work
  carried by a squash, cherry-picked onto develop, or replaced. Ting has about 45 of them, moot 7 and ccvcslib 3.
  Patrol keeps flagging them, and the lanes cannot clear them. `--drop` still refuses partners, attempts left and
  zone or attempt folders.
- **Joined by content.** Plain remove now counts a branch as joined when its changes are already on the zone or
  the origin branch by patch-id or by tree at the paths it changed. Its tip is kept under `refs/wuji/dropped/`.
- **`--force` never refuses for the folder's state.** The caller retires the folder. Wuji keeps the branch tip and
  a snapshot of any unsaved work under `refs/wuji/dropped/`, so nothing is lost. Only a held lock, an unreachable
  folder or a failed git stop it, and each of those changes nothing.
