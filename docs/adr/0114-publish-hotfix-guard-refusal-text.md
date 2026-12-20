# 0114: publish-hotfix tells a guard's refusal from a remote's

- Date: 2026-12-20
- Decided by: Kong's wording, Coord-land #16315 via Orc #16316, as built in land ce7b513c. Recorded by
  Designer-Wuji.
- Spec changed: SPEC-land 11 (PushRefused, step 1's rule check); SPEC-cli 06 (publish-hotfix's push-refused line).

## Why
- **The case.** publish-hotfix's PushRefused carried one kind of reason. A guarded local origin's guard writes its
  own text, and wrapping it in a push refusal's words garbled it.
- **The change.** The refusal is a HotfixRefusal. `Push` is the remote's refusal, worded as publish's. `Guard`
  is a guarded local origin's guard or rule text, printed as is. Only a guarded local origin gives Guard. An origin
  with no evidence rule now says `the origin has no evidence rule`, beside `the origin's rule lacks <items>`.
  promote keeps gitio's PushRefusal.
