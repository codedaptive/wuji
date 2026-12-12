//! cli's validation group: tests that sit through a real product timeout, so they need wall time.
//! Run by GROUP=validation.
#[allow(dead_code)]
#[path = "../common/json.rs"]
mod json;
#[allow(dead_code)]
#[path = "../common/support/mod.rs"]
mod support;
#[allow(dead_code)]
#[path = "../across_kits/bisect_backup/fixture.rs"]
mod bisect_fixture;
#[allow(dead_code)]
#[path = "../status_need_runs/observe.rs"]
mod observe;
#[allow(dead_code)]
#[path = "../status_need_runs/need_fixture.rs"]
mod need_fixture;
#[allow(dead_code)]
#[path = "../folder_runs/keep_fixture.rs"]
mod keep_fixture;
#[cfg(unix)]
mod keep_pending;
mod need_folders_wait;
// An exec bit and a FIFO: its one test runs a #!/bin/sh formatter script blocked on a mkfifo pipe.
#[cfg(unix)]
mod formatter_timeout;
// An exec bit and a FIFO: its one test runs a #!/bin/sh probe script blocked on a mkfifo pipe.
#[cfg(unix)]
mod bisect_probe_timeout;
