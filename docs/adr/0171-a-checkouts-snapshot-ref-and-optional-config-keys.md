# ADR 0171: a checkout's snapshot ref, and the optional config keys

- Date: 2026-12-25
- Decided by: Designer-Wuji while Bob was away. Orc-Wuji #26811 chose the snapshot ref, taking Designer-Wuji's pick
  in #26810. Orc-Wuji #26808 chose the four config lines, from cli's WO-cli-config-optional preflight.

## What changed in the spec
- **SPEC-snapshot.** SnapshotTarget becomes an enum: `Request {zone, request, attempt, actor}` and `Checkout {branch,
  actor}`. A checkout's snapshot ref is `refs/wuji/checkout-snap/<branch name>`. Its snapshot commit carries no
  trailer. folder remove deletes the ref with the checkout's branch, and uninit deletes it with the rest of
  `refs/wuji/`.
- **SPEC-checkouts "Orders".** WO-gitio-checkout-types gains the enum. A new order, WO-snapshot-checkout, builds the
  Checkout target.
- **SPEC-checkouts "Configuration".**
  - The next for an absent key names the real flag: `--origin`, `--integration` or `--remote`.
  - Each key has an accessor that answers bad-config when the key is absent.
  - A re-init that leaves a key out keeps its value.
  - Making a folder takes the config's floor when it is set, else DEFAULT_FLOOR_BYTES.
  - guard status shows an absent key as JSON null.

## Why
- SnapshotTarget held only a zone and a request, so C1 named no snapshot ref for a checkout. The checkout's branch
  is its identity (ADR 0170). A namespace of its own, outside `refs/wuji/snap/<zone>/<request>`, means no zone or
  request name can ever collide with a branch name.
- The next written at ADR 0169 read `init --<key> <value>`, and that is no flag a user can type.
- init as built keeps the other keys it is not given (cli's preflight, Orc #26808). These three keys follow the same
  rule.

## Not chosen
- `refs/wuji/snap/<branch name>`. A branch named like `<zone>/<request>` would land on a request's ref.
