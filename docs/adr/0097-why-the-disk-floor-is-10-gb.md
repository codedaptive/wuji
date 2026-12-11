# 0097: Why the disk floor is 10 GB

- Date: 2026-12-11
- Decided by: Bob, through creator, from the third round of outside reviews: "say why, and make it a setting with a
  smaller default if the reason allows". The designer kept the default while Bob is away; it is on his next-review
  list.
- Spec changed: SPEC-folders WO-folders-1, "Why 10 GB".

## Why
- **It is already a setting.** `ccwuji init ... --floor-bytes <n> --replace` sets it per repository (SPEC-cli 01).
- **The reason does not allow a smaller default.** The floor is checked when a folder is made, but the disk fills
  later, as the agents build in their folders. Build output measured about 4 GB per agent folder: tessera's 30 trees
  once held 125 GB (the feature list's own figures). macOS shares a parent's build output copy-on-write; Linux does
  not, and Windows copies it whole. So 10 GB leaves room for about two builds after the folder that passed the
  check. A smaller default would turn the floor into a check that passes just before the disk runs out.
- **The cost falls on small repositories.** Their builds are small, so they can lower the floor themselves. The
  README says why next to the setting.
