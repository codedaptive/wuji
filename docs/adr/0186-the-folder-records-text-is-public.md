# 0186: the folder record's text is public

- Date: 2026-12-26
- Decided by: folders (WO-folders-folder-records-runners, develop 418332350) under house rule 1, recorded on Orc's
  request (#29486) for finding ozyxykkk#1. Written by Designer-Wuji. Bob away (RD-away); for his review.
- Spec changed: SPEC-folders (Wave 5: "The record's text, public").

## Why
- folders' runner of contract::folder_records (ADR 0185) has to seed folders with records. Writing that JSON again
  in the test would be a second copy of the record's encoding, which house rule 1 forbids. So folders::record
  exports encode_folder_record, CheckoutRead and encode_checkout_record, and the runner calls them.
- decode_folder_record and record_path were already public with no spec line. The same line now names them, so
  folders' public record surface is written down in one place.
- The encoders stay in folders, the one crate that writes a record. House rule 1 puts a function in the lowest
  crate covering all its callers, and every caller is in folders or its own tests.

## Not chosen
- Moving the encoding to wuji-types: no crate below folders writes or reads a record, so nothing would gain.
- Keeping a JSON literal in the runner: a second copy that could drift from the real encoding. The one literal left
  is the undecodable seed, which is not a record.
