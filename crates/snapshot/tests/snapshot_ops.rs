// codechi:test zut
mod no_log;

use git_memory::GitMemory;
use no_log::NoLog;
use snapshot::Snapshot;
use std::sync::Arc;
use system_memory::Memory;
use wuji_api::contract::SnapshotOwner;

struct Owner {
    git: GitMemory,
    files: Arc<Memory>,
    log: NoLog,
}

impl SnapshotOwner for Owner {
    type Snapshot<'a> = Snapshot<'a, GitMemory, NoLog, Memory>;

    fn snapshot(&self) -> Self::Snapshot<'_> {
        Snapshot::new(&self.git, &self.log, &*self.files, &*self.files)
    }
}

fn fresh() -> Owner {
    let files = Arc::new(Memory::new());
    let top = if cfg!(windows) { r"C:\repo" } else { "/repo" };
    Owner { git: GitMemory::new(top).with_files(files.clone()), files, log: NoLog }
}

fn git(owner: &Owner) -> &GitMemory {
    &owner.git
}

wuji_api::contract_cases!(snapshot_ops, fresh, git);
