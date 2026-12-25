# ADR 0168: dropped refs at removal, and the checkout refusal's text

- Date: 2026-12-25
- Decided by: Designer-Wuji while Bob was away, on Orc-Wuji #26770 (Dan's land inventory) and Coord-gitio #26761,
  under ADR 0141 and ADR 0161.

## What changed in the spec
- **SPEC-separation, "What leaves".** A new row covers the verbs that keep a given-up folder's work under
  `refs/wuji/dropped/`: `folder drop`, `folder remove --drop` and `--force` of a request or zone folder, and `folder
  restart`. They leave with request and zone folders. The caller keeps a given-up folder's tips itself, at its own
  folder-remove time, in a ref namespace of its own outside `refs/wuji/`.
- **SPEC-separation, "Data at removal".** Refs already under `refs/wuji/dropped/` stay where they are and stay
  readable with git. They go only by name through `ccwuji sweep --ref`, or through `uninit` after its warning
  names them.
- **SPEC-checkouts.** FolderError::CheckoutFolder's text is `<path> is a Wuji checkout, which has no zone, request
  or attempt`.

## Why
- Dan's land reads `refs/wuji/dropped/` to find a given-up request's tips, and no row said what happens to it. The
  key is a zone and a request, which are workflow (ADR 0164). So the writers leave with the folders they serve.
- Removal deletes no data (ADR 0141), so refs already written stay.
- The caller's own copy goes outside `refs/wuji/` because `uninit` deletes every ref under `refs/wuji/` in one
  transaction (SPEC-cli 09). A caller's copy kept there would be deleted with Wuji's.
- The refusal text is the reason folders already gave under NotAFolder, so cli's words do not change.

## Not chosen
- Letting the caller write its copy under `refs/wuji/dropped/`. Wuji would then delete a record it did not make,
  and sweep and uninit would treat the caller's refs as Wuji's.
