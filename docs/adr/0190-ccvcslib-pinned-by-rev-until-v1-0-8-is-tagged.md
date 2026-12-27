# 0190: ccvcslib pinned by rev until v1.0.8 is tagged

- Date: 2026-12-26
- Decided by: creator, #30052 ("Commit the Wuji pin by exact git rev instead of unpublished tag"); Orc-Wuji pinned
  it in orc zxlqrnvn (2a1aa9860). Spec written by Designer-Wuji from Kong #30065 (Orc #30067). For Bob's review.
- Spec changed: SPEC-gitio Step 2, "The pin" (the rev, its branch and version, what v1.0.7 and v1.0.8 change), and
  the contract line of its last section ("the pinned commit").

## Why
- **ADR 0003 pins ccvcslib by tag.** A tag never moves, so the contract Wuji builds to is fixed. The spec's pin
  line still named v1.0.6, though Cargo.toml had moved to v1.0.7 without a spec line.
- **v1.0.8 is needed before its tag is published.** ccvcslib's 1.0.8 hotfix makes q68 answer `MissingSource` when
  Git for Windows prints a warning before git's missing-ref refusal, and reads Git for Windows' gitfile wording as
  `NotAWorkingCopy`; creator asked for a Windows run on the integrated revision that carries it. creator had the normal GitHub source checked: it resolves
  `hotfix/fetch-ref-1.0.8` to affdbd88eed501f1aa4dde88fb64df9559a79272. The tag v1.0.8 is not published yet.
- **An exact rev fixes the contract as well as a tag does.** A rev names one commit; a branch name would not.
  Cargo.lock resolves ccvcslib 1.0.8 at that commit.
- **The tag comes back.** When ccvcslib publishes v1.0.8, the pin names the tag again, as every pin before it did.
  That is a one-line orc change, with no spec change beyond the pin line.
