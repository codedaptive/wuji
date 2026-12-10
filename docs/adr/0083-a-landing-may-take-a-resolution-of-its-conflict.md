# 0083: a landing may take a resolution of its conflict

- Date: 2026-12-09
- Decided by: Bob, 2026-12-09, relayed by creator: "build 'ccwuji land <squash> --resolution <commit>' as
  Designer-Wuji laid it out". Written by Designer-Wuji from the layout Bob approved.
- Spec changed: SPEC-land 03 ("A landing on a resolution", and the two lines that point to it), SPEC-land 07
  (bisect names a resolved landing); SPEC-cli 06 (`ccwuji land <commit> --resolution <commit>`, and the lines
  publish and bisect add); SPEC-cli 08 (land's help row).

## Why
- **A team's flow needed it, and Wuji could not do it.** codeteam's landing flow, approved by Bob, sends a
  conflict at landing that touches only the build manifests and lock files back to no zone: the reviewer resolves
  it at landing. Before this, a conflicted landing moved nothing and went back to the zone (SPEC-land 03). No verb
  landed on a resolution: resolve works only in a request folder, and commit-files needs a landing in flight.
- **Wuji still makes the landing merge.** It takes only the resolution's tree, with parents [integration, squash]
  and the plain landing message. So the reviewed squash is never rewritten, an approval naming it still names what
  landed, and every reader of a landing merge (back-out, publish, bisect's walk of the first parents) sees the
  shape it always has.
- **The resolution may change only the conflicted files.** The rest of the tree must equal the merge git made,
  so a resolution cannot carry an unreviewed change past the landing. A landing that merges clean, or fast-forwards,
  takes none: there is nothing to resolve, and a resolution there could only add such a change. What the resolver
  writes into the conflicted files is theirs; Wuji reads no file's content, as at any landing.
- **The evidence rule is unchanged.** The squash carries the evidence the rule asks for, as before. The resolution
  is part of the landing, which the integration run then proves, and publish's evidence is checked on the batch's
  integration commit as always.
- **The record names it.** landing.json's member and the land op carry the resolution commit and the paths it
  resolved, so back-out drops it with its batch and publish and the landing status can name it. The landing
  message stays a plain one, so bisect reads the resolution from the land op's values.
- **A twin, not a new arm.** The new entry answers its two refusals beside BatchLandAnswer, so cli's matches on
  land's answer keep building, as ADR 0066's twins do.
- **Who may resolve, and which conflicts, stay the caller's.** Wuji checks what git can show. Whether only build
  files may be resolved at landing, and by whom, is the landing script's rule, as who may land is (SPEC-land 00).
