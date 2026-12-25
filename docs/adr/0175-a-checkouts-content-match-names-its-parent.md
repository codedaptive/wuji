# ADR 0175: a checkout's content match names its parent

- Date: 2026-12-25
- Decided by: Designer-Wuji while Bob was away, on Director-Wuji #27246. This corrects my own ruling on Orc #27208,
  which accepted folders answering `ContentOn::Zone` for a checkout because the code was built that way.

## What changed in the spec
- **SPEC-checkouts "Joined, for a checkout".** A checkout whose changes are on its parent only by content is
  answered with a new wuji-types arm, `ContentOn::Parent`, not `ContentOn::Zone`. The line names the parent, and
  JSON `kept.on` is `parent`. `Zone` and `Origin` stay a request folder's, and leave with request folders.

## Why
Bob rejected zones and work orders in Wuji's construction as well as in its words (Director #26479, ADR 0158): a
checkout knows only its parent. cli already words the answer by the parent, so the output was right. But folders
built the answer as `Zone`, and cli turned it into the parent with a (Zone, Checkout) match arm. That leaves the
zone in the checkout's construction, and it ties the checkout's answer to a type that leaves with request folders.
Giving the checkout its own arm keeps the zone out of the checkout path entirely. It also lets removal later delete
`Zone` and `Origin` without touching checkouts.

## Not chosen
- Keeping `ContentOn::Zone` with a comment that the parent stands in for the zone. That is how the leak happened in
  the first place: a team concept carried into a standalone answer because the type already existed.
