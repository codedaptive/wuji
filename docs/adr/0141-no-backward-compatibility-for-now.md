# 0141: no backward compatibility, for now

- Date: 2026-12-24
- Decided by: Bob, through creator, to Orc-Wuji and Director-Wuji, effective 2026-12-24: Code Chi has no
  backward-compatibility requirement for now. In active and planned work, drop scope that exists only for
  compatibility: release blockers, legacy aliases, fallbacks, migrations, and tests that exist only to support earlier
  versions. Coordinate the current callers when an interface changes. Bring a concrete compatibility need to Bob, with
  the example, before any such work. No deletion of data is authorized. Designer-Wuji wrote it into Wuji's spec while
  Bob was away.
- Spec changed:
  - SPEC-cli 01 gains "Earlier versions of Wuji": no order carries compatibility-only scope; an interface change
    moves its current callers in the same set; a concrete need goes to Bob first; no data is deleted for it; what is
    already built stays until Bob orders its removal.
  - SPEC-api, SPEC-gitio, SPEC-join, SPEC-snapshot and SPEC-oplog: every re-export of waves 1 to 4 goes in one set
    after wave 4, not in the last wave.

## Why
- **Scope for earlier versions has a cost in every order.** A reader of an old format, an old spelling kept beside
  the new one, or a migration costs code, tests and review in every order that touches it. Bob judged that cost not
  worth paying for now.
- **Callers move with the interface.** Without a compatibility requirement there is nothing to keep an old form for,
  so the house rule's "no partial migrations" applies across versions as well as across crates.
- **Data is not code.** Dropping a compatibility path never permits deleting or rewriting what an earlier version
  wrote. Bob authorized no data deletion.

## Applied when written
- The active release-line orders (WO-land-15, WO-cli-10; SPEC-land 15, SPEC-cli 10) hold no compatibility-only row,
  so neither changes.
- Every re-export of an item moved to wuji-types, waves 1 to 4 (gitio's, oplog's, and those of folders, snapshot
  and join), goes in one set after wave 4, with the remaining callers in cli and land changed in that set, rather
  than in the last wave. The `HooksPathSetting` alias goes in that set, and no re-export is added after wave 4
  (SPEC-api "The re-export", SPEC-gitio, SPEC-join, SPEC-snapshot, SPEC-oplog; Coord-oplog through Orc-Wuji).
- Wave 4's own re-exports go in that set too, not in wave 4. Its members are built and pinned with them, and cli's
  pinned member compiles against them, so dropping them in wave 4 would mean cutting and pinning oplog and cli again
  for no gain over the set after it.
- land's forms without `_settling` still go once cli calls the settling forms (SPEC-land 01).
- oplog's four `OLD_*` trailer keys stay: they read the `Mortar-` trailers in commits already in history, which is
  data, and they are among the built paths below.

## Built, and kept until Bob orders their removal
The decision covers active and planned work. These paths are built and named in the spec. Each exists for state or
habits from an earlier version, and none is removed by this ADR:
- the rename's move (folder, hooks, refs) and the readers of the old names: `Mortar-` trailers, the
  `mortar-regenerate` attribute, the old guard hook script, and install's handling of a pre-rename install (ADR
  0027; SPEC-oplog "The rename's move", SPEC-cli 01 and 07, SPEC-join, SPEC-land 06);
- the landing state's one-landing form, read as a batch of one and still written for a single landing so older
  readers see no change (SPEC-land 03);
- undo's refusal of a resolve recorded before Wuji kept the paused join's state (SPEC-cli 04);
- a config written before ADR 0031, with no evidence rule (SPEC-cli 01 "Config").
Records that read an absent key as empty (op-log values, guard.json's lists, a folder's `kept` without `on`, a
savings line without `repo`) are ordinary optional fields as much as compatibility, and stay.

## Not chosen
- **Removing the built paths now.** That is new work outside the active milestone, and some of it reads state real
  repositories may still hold. It waits for Bob's order.
- **A version check that refuses state from an earlier Wuji.** It would be new compatibility scope of its own.
