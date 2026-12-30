# ADR 0192: the merge TOML moves to .code-chi/wuji.toml

- Date: 2026-12-29
- Line: develop-1.4.x only. develop-1.3.x and the installed 1.3.1 are unchanged.
- Decided by: Bob, Code Chi config adoption on the next feature line (creator #31515, product TOML only per
  creator #31521), relayed by Director-Wuji #31523 and Orc-Wuji #31526 and #31528. The shape was written by
  Designer-Wuji (#31530, #31532).

## What changed in the spec
- SPEC-cli 01, Config, `merge.union_tables`: the optional TOML file's home is `<git-common-dir>/.code-chi/wuji.toml`,
  read with ccutillib's config-file reader. `<git-common-dir>/wuji/config.toml` is still read.
- With both TOML files present, equal maps are read once, and maps that differ are a configuration error naming
  both files. Reading never writes.
- New verb `ccwuji config-relocate` copies the old file to the new home. It is the only way the file moves; it
  refuses with exit 2 when the new file holds a different map, and never edits or removes the old file.
- The JSON config, its keys, its map and the existing checks for a path duplicated between the JSON and TOML maps
  are unchanged.

## Why
- Bob approved moving each product's own settings to `.code-chi/<product>.toml` through ccutillib's config-file
  reader. The rules were to keep existing settings, keep reading the old files, move a file only when explicitly
  asked, never overwrite on a conflict and never change a file on a read. Only the TOML file is product-owned TOML,
  so only it moves.
- A refusal, rather than a precedence order between the two files, is the only rule under which neither file can
  silently override the other.
