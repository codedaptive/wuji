# 0091: a verb's own folder that is not a Wuji folder

- Date: 2026-12-10
- Decided by: Designer-Wuji, on cli's question after a review finding on its newcomer-gaps squash. Bob is away;
  the spec had no answer for this case.
- Spec changed: SPEC-cli 01 ("The owner a refusal names", "A folder that is not a Wuji folder"); SPEC-cli 02 save's
  next in an attempt folder, written as built.

## Why
- **The answer was false for this case.** When a verb found that its own request or attempt folder was not a Wuji
  folder, it printed the words for a path in the way of a new folder: "is in the way", next "choose another path".
  The verb had chosen no path; the folder was its own.
- **The why is cli's own words.** `<path> is not a Wuji folder: <reason>` is what `ccwuji folder remove` already
  says for this case.
- **The next goes to the person who can act.** A folder with no Wuji record has nothing a ccwuji verb can act on.
  cli first proposed `ccwuji folder remove <path> --drop` as the next. But remove is one of the verbs that meets
  this refusal, so that next would send the reader back to the same refusal. The zone coordinator cuts request
  folders, so the next is to ask it for a new one.
- **The owners, written down.** cli's squash gave each folders refusal an owner. The spec said only that a
  refusal names one. The two owner words it uses, `this request` for the request's work and `this request's
  folder` for files in the way of a move, are now said once, in SPEC-cli 01.
- **Settled with cli as it built this.** restore's folder moves count as its own folders. widen's are its own when
  they are this zone's request or attempt folders; any other path is named as not a Wuji folder, never as in the
  way, since widen makes no folder. An own-folder NotAFolder is exit 3 everywhere, a record rewrite's included:
  its old exit 5, whose next was a repeat, could never succeed.
- **Settled again with cli's build.** narrow follows widen. The record's kind, not the caller's folder, decides
  what is own for a harness verb. A zone folder's own refusal names the zone's coordinator. An agent verb in a
  folder that was never Wuji's names the harness as owner, since no request exists there to own it.
