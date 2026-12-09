# 0061: the guard lets git pack the refs

- Date: 2026-12-08
- Decided by: creator #11240 (git's automatic pack-refs refused on guarded repositories), Orc-Wuji's probe and
  recommendation (#11241), taken as given, for release 0.9.3. Written by Designer-Wuji while Bob is away.
- Spec changed: SPEC-land 06 "A pack of the refs".

## Why
- **gc failed on every guarded repository.** git 2.56's pack-refs, on the files backend, writes each loose ref into
  packed-refs in one transaction (`0… X`) and removes the loose file in another (`X 0…`). The guard read the
  first as a creation and the second as a deletion of the origin or integration branch, and refused both, so
  `gc --auto` and maintenance failed.
- **Neither line moves the ref.** The copy writes the value the ref already has; the removal leaves the packed copy
  holding the same value. So both are allowed exactly when those facts hold, and every other create or delete is
  refused as before.
- **The cost, named:** a hand-made delete of a ref whose loose and packed copies agree reads the same as a pack's
  removal. That state lasts only through a pack. The other way, setup turning automatic packing off on guarded
  repositories, is creator's to choose meanwhile; it would leave every guarded repository's refs loose for good.
