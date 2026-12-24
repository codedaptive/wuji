// codechi:test zut
use git_memory::GitMemory;
use snapshot::Snapshot;
use std::sync::Arc;
use system_memory::Memory;
use wuji_api::contract::SnapshotOwner;

struct Owner {
    git: GitMemory,
    files: Arc<Memory>,
}

impl SnapshotOwner for Owner {
    type Snapshot<'a> = Snapshot<'a, GitMemory>;

    fn snapshot(&self) -> Self::Snapshot<'_> {
        Snapshot::new(&self.git, &*self.files)
    }
}

fn fresh() -> Owner {
    let files = Arc::new(Memory::new());
    let top = if cfg!(windows) { r"C:\repo" } else { "/repo" };
    Owner { git: GitMemory::new(top).with_files(files.clone()), files }
}

fn git(owner: &Owner) -> &GitMemory {
    &owner.git
}

wuji_api::contract_cases!(snapshot_ops, fresh, git);
