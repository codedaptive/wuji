# 0111: ccwuji zone set writes one zone's paths and keeps the rest of the config

- Date: 2026-12-17
- Decided by: Designer-Wuji while Bob is away, for Dan land's need (Dan #35530, through creator #15760 and Orc
  #15761). The verb is Orc's recommendation, with its op and undo left out (below). Creator has ruled that Dan's
  tool-path needs go ahead without approval (#15209); Bob sees this on his return.
- Spec changed: SPEC-cli 01 "Config" (a second writer), SPEC-cli 05 (`ccwuji zone set`, and unknown_zone_report's
  next), SPEC-cli 08 (its help row), SPEC-oplog "What a name may hold" (`oplog::zone_is_valid`, the zone rule's one
  home, which `--add` calls; Orc #15772).

## Why
- **The case.** Dan sets one zone's paths, such as each test folder's `conftest.py` so Jin can list the tests, and
  the root files, and then `ccwuji folder refresh` sets the zone folder to them. init was config.json's only writer.
  A repeat with other values is refused, and `--replace` writes the whole file from its flags. So every key not
  given again (`floor_bytes`, `cap_bytes`, the formatter, the evidence rule, the other zones) went back to its
  default or was lost. unknown_zone_report's next asked for init's whole command, with every setting the config
  already held. Dan will not edit Wuji's file by hand, and should not: the file is Wuji's own.
- **The verb.** It writes one zone's paths, and the root files when asked. Every other key is read and written back
  unchanged. Its value form is init's `--zone`, so a zone's paths read the same in both verbs.
- **The `folders` lock.** init takes no lock: it sets a repository up once. zone set runs while folders are made,
  and each writer writes the whole file from what it read, so of two at once the later would drop the earlier's
  change. The `folders` lock serializes the writers. A reader needs none, since the file is replaced whole by a
  rename.
- **No op and no undo.** Orc asked for an op so undo restores the paths. The op log holds ref moves, and the config
  is a file no ref holds; init records no op either. Holding a file's content in the op log would be a new kind of
  op for one key. The answer names the old values instead, so a second zone set puts them back.
- **Not changed.** init's repeat and `--replace` stand as they are.
