# 0184: an unreadable folder in the stand-ins, and its test marks

- Date: 2026-12-26
- Decided by: Designer-Wuji on Orc's choices (#28970, #29009) for folders (#28961, #29008), from gitio's finding
  uykptxqq#2. Bob away (RD-away); for his review.
- Spec changed: SPEC-api (FileSystem's remove_tree row; system-memory "What a test can set"; the file_system
  contract's make_unreadable).

## Why
- **The gap.** No contract case held a folder whose listing is refused when it is removed. The real remove_dir_all
  refuses a mode-000 folder with PermissionDenied and removes nothing; the stand-ins removed it. A test over a
  stand-in could pass where the real system refuses.
- **The target case is shared.** list, measure_tree and remove_tree of a listing-refused target refuse it with
  PermissionDenied and remove nothing, and entry still answers it, since a mode-000 folder's own facts can be read.
  make_unreadable, until now scoped to measure_tree's failing entry, sets that state for all three, so gitio's next
  contract case can use it on the target.
- **A deeper folder is not.** The real walk may remove a refused folder's siblings before it meets it, and a real
  mode-000 folder's children are denied where the stand-in still answers them. So remove_tree of a folder holding a
  refused folder below answers an Err, and what is left is unspecified; no shared case relies on it.
- **Two public test marks.** system-memory's refuse_listing is a new public method a test sets, and
  fail_entry_at, already used by many tests, was never named in "What a test can set". Both are named there now,
  each with what it changes and what it leaves alone. The contract owner's make_unreadable calls refuse_listing,
  not fail_entry_at, since a mode-000 folder still answers entry.

## Not chosen
- Making fail_entry_at refuse listing as well: entry of a mode-000 folder succeeds, so one mark could not stand for
  it, and tests that need a failed entry would change meaning.
- Specifying what remove_tree leaves below a refused folder: the real answer depends on the walk's order.
