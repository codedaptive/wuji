# 0071: folder remove --drop keeps an unjoined request under refs/wuji/dropped

- Date: 2026-12-09
- Decided by: Bob ("it's a gap in Wuji's charter, so build it", 12-09, relayed by creator #11910), on Orc-Wuji's
  proposal (#11320) and the questions Designer-Wuji listed for him (#11321). The forms are Designer-Wuji's, written
  while Bob is away. Folders builds it after the set-aside work, cli its row.
- Spec changed: SPEC-folders WO-folders-5 ("Drop", "Dropped refs are kept", sweep_refs' extra refs); SPEC-cli 05
  (`folder remove --drop`, `sweep --ref`).

## Why
- **No request could be let go.** remove takes a folder only once its branch has joined, so a request that is recut,
  or abandoned mid-join, stays for good: five request folders (four of cli's, one of folders') were parked on this,
  and every other request's status listed overlaps with them.
- **Nothing is lost.** Bob's condition. The branch tip is kept when it has not joined. The folder's snapshot is kept
  when its files hold unsaved work, taken just before, so the files as they stand are in it. They are two refs,
  `branch` and `snapshot`, under one folder per drop named by the op's id. A snapshot reaches the HEAD it was taken
  on, and a later move of the branch leaves that HEAD behind. A drop of a recut name keeps its own refs beside an
  earlier drop's.
- **The four questions.**
  - A join paused partway: no refusal. The paused state lives in the folder's git dir and goes with it, the request
    ref has not moved, and what resolve wrote is in the snapshot.
  - A request that is another's partner: refused. Its branch gone, the other request's next join would read it as
    its zone's tip (`joined or gone`), and the work it was cut on would leave its base unannounced. Release that
    request first, or drop it too.
  - Who may run it: Wuji checks no role, as for remove. The harness decides, and the op names the actor. It is not
    one of the agent's verbs.
  - Sweeping refs/wuji/dropped: never unasked, since keeping them is the point. One goes by name with `sweep --ref`,
    the one place under `refs/wuji/` that the extra refs accept.
- **Not taken.** Refusing unsaved work, as Orc's first form did: dropping a folder mid-resolve would then mean
  putting its files back by hand first, for work that is being let go anyway. A save first, as join does: save's
  check refuses paths outside the request's, and a drop would then fail on the work it is meant to set aside.
