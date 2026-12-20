# 0113: a squash message keeps the caller's trailers in its final block

- Date: 2026-12-20
- Decided by: Orc-Wuji's choice as built (#16245), recorded by Designer-Wuji.
- Spec changed: SPEC-land 01, "The caller's message".

## Why
- **The case.** A caller's `-m` text that ends in trailers (Co-Authored-By, Signed-off-by) had them buried above
  Wuji's `- <request>:` lines. git then no longer read them as trailers.
- **The change.** The caller's last-paragraph trailer block moves into the squash's final block, ahead of Wuji's
  trailers. Every other line stays where it was. With no message, or no trailer block, the message is unchanged
  byte for byte.
