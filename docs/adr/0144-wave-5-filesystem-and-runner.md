# 0144: wave 5's FileSystem and Runner methods, and what the program passes in

- Date: 2026-12-24
- Decided by: Designer-Wuji, while Bob was away (RD-away), from cli's survey of its own platform calls (the cli
  lane, on its zone at develop 26c05c0c0), asked for so that wuji-system's member is not grown mid-set. On Bob's
  review list.
- Spec changed:
  - SPEC-api "Wave 5": how each of cli's 103 platform calls is met. FileSystem gains write_new,
    write_whole_synced, create_dir, remove_dir and canonicalize. Runner gains start_detached and run_attached, with
    ChildEnd in wuji-types. Their contract cases.
  - SPEC-cli "Wave 5": the program also reads the temp folder, this binary's path, the guard hook's stdin and
    whether stdin and stdout are a terminal, and gives a verb that asks the person a closure for it. The time and
    the process id outside a repository come through Clock and ThisProcess.

## Why
- **Only what no method does gets a method.** 56 calls already match a method. The 12 reads as text are `read`
  plus a UTF-8 step verbs makes itself, so they need nothing new. What is left is ten file calls no method does
  (an exclusive create, a synced write, an empty folder's removal), eight strict canonicalizes whose `.ok()`
  tests would change under realpath_forgiving, one single-level create whose error names its level, and ten
  child-process calls.
- **Each new method is std's behaviour, unchanged.** verbs keeps every decision cli makes today. The methods
  hold only the platform code, so the stand-in and the real one can be held to one contract suite.
- **Two Runner methods, not one with options.** mootx01's start is detached and never waited for. The chained hook
  inherits stdout and stderr, may take stdin, and is waited for with no limit, because git waits for its hooks. One
  method with flags would let a caller ask for a detached child with piped input, which nothing needs.
- **The savings line gains a sync.** `append_line` syncs, and cli's savings write does not. One more sync per
  command was judged cheaper than a second append method that differs from the first only in durability.
- **The process's own state stays in the program.** The working folder, the temp folder, this binary's path, the
  environment, stdin and the terminal are what SPEC-cli already calls the program's. Install's prompt already
  takes its asking as a closure, so that pattern is the rule for any verb that asks the person something.
- **Clock and ThisProcess already exist.** They are wave 2's traits with a real implementation and a stand-in, so
  the time and the process id that install and the MOOT hand-off read need no new method. A verb in a repository
  reads the time through LogOps' unix_now, as disk and sweep do.
