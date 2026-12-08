# 0051: an evidence rule item met by any one of several names

- Date: 2026-12-07
- Decided by: Bob, 2026-12-07, through creator (#9911, to Orc-Mortar and Designer-Mortar): "a repo's evidence rule
  for publish (and land) must accept any one of several evidence names, not only all of a list. For example,
  publish proven by ccjin-proven or g7-passed or comments-only or hotfix-tested. codeteam records which one applies
  to each publish." It is the eighth gap in codeteam's move to ccwuji, first in the queue with the others.
  Designer-CodeteamJJ sends the exact names with its gap list; they are the repository's config, not the spec.
  Written by Designer-Mortar while Bob is away; the form below is the designer's.
- Spec changed:
  - SPEC-land 10 "The rule": a list's item is a name or names joined by `|`, met by any one of them; every item of a
    list must hold; missing_evidence, EvidenceGap and the checked entries' `names` carry items as written.
  - SPEC-land 06: the guard judges `publish` and `hotfix` items by the same rule, and its refusal names an item
    with alternatives as `one of <a>, <b>`. SPEC-land 11: the hotfix list holds items too.
  - SPEC-cli 01 "Config": each `--require-land`, `--require-publish` and `--require-hotfix` value is an item, each
    name checked by the name rule; init's usage shows `<name>[|<name>...]`.
  - SPEC-cli 06 "Evidence answers": an item with alternatives reads `one of <a>, <b>`, and its next records any one.

## Why
- **All of a list, any one of an item.** Every list keeps its meaning: each item must hold. An item may now name
  alternatives. So a rule can ask for both a review and one of several proofs, as in `{"land": ["approval"],
  "publish": ["ccjin-proven|g7-passed|comments-only|hotfix-tested"]}`. Asking only "any one of a list" could not
  say "approval, and one of these".
- **`|` inside the name lists.** A name is lowercase letters, digits and `-`, so `|` is never part of one, and a
  string with it reads one way only. EvidenceRule and HotfixRule keep their types, so nothing that builds or reads
  them breaks, and no set is needed. Every config init wrote before stays valid and means what it meant, since
  init's name check refused `|` until now. The same string goes in the config, on init's command line and in the
  JSON answers. land changes first, and cli's init check and texts follow it.
- **One rule for every reader.** missing_names decides for land, publish and the hotfix checks, and the guard
  decides by the same rule, so a commit that publish lets through is never refused by the guard, nor the reverse.
- **The hotfix list too.** It sits inside the same `evidence` key and is read the same way. A second grammar for
  one key would be a rule to learn for nothing.
- **Which name applied is the caller's.** Wuji asks only that one name of an item is recorded. The record names it,
  and `ccwuji evidence list` shows it.
- **Not chosen:**
  - Nested JSON arrays (`[["a", "b"]]`): EvidenceRule's types would change, breaking cli's builders and every
    reader, for the same meaning, and init's flags would still need a one-string spelling.
  - A list-wide "any" switch: it cannot ask for an approval and one of several proofs at once.
