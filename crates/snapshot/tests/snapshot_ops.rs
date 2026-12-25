// codechi:test zut
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use snapshot::Snapshot;
use std::sync::Arc;
use system_memory::Memory;
use wuji_api::contract::SnapshotOwner;

struct Owner {
    git: &'static GitMemory,
    log: LogMemory<'static, GitMemory>,
    files: Arc<Memory>,
}

impl SnapshotOwner for Owner {
    type Snapshot<'a> = Snapshot<'a, GitMemory, LogMemory<'static, GitMemory>, Memory>;

    fn snapshot(&self) -> Self::Snapshot<'_> {
        Snapshot::new(self.git, &self.log, &*self.files, &*self.files)
    }
}

fn fresh() -> Owner {
    let files = Arc::new(Memory::new());
    let top = if cfg!(windows) { r"C:\repo" } else { "/repo" };
    let git: &'static GitMemory = Box::leak(Box::new(GitMemory::new(top).with_files(files.clone())));
    Owner { git, log: LogMemory::new(git), files }
}

fn git(owner: &Owner) -> &GitMemory {
    owner.git
}

wuji_api::contract_cases!(snapshot_ops, fresh, git);
