# 0133: macOS means Apple silicon, from macOS 11

- Date: 2026-12-23
- Decided by: Bob, who retired Intel macOS across Code Chi (passed on by creator). Written into the spec by
  Designer-Wuji.
- Spec changed: SPEC-platforms. macOS is Apple silicon (arm64) only, with the installer's refusal of an Intel Mac,
  and the floor moves from macOS 10.13 to macOS 11.

## Why
- **Bob's call, for every Code Chi tool.** Intel Macs are no longer built for, so Wuji's release has no
  x86_64-apple-darwin asset. install.sh says so plainly before it downloads anything, instead of failing later
  on a missing asset.
- **The floor follows the hardware.** macOS 11 is the first macOS that runs on Apple silicon, so a floor of 10.13
  names systems no supported Mac can run. The free-disk call that set the old floor (ADR 0035) needs 10.13, which
  every macOS from 11 on has, so nothing in Wuji asks more of the system than before.
- **Linux and Windows are unchanged.** They stay x86_64, portable by design (ADR 0045).

## Not chosen
- **Keeping an Intel build unsupported but published.** It would still need building and signing, for a platform
  Bob has retired.
