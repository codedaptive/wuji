// codechi:test zut
use git_memory::GitMemory;
use join_memory::JoinMemory;
use oplog_memory::LogMemory;
use snapshot_memory::SnapshotMemory;
use std::sync::Arc;
use system_memory::Memory;
use wuji_api::contract::LandOwner;

struct Owner {
    git: &'static GitMemory,
    log: LogMemory<'static, GitMemory>,
    join: JoinMemory<'static, GitMemory>,
    snapshot: SnapshotMemory,
    files: Arc<Memory>,
}

fn fresh() -> Owner {
    let files = Arc::new(Memory::new());
    let top = if cfg!(windows) { r"C:\repo" } else { "/repo" };
    let git: &'static GitMemory = Box::leak(Box::new(GitMemory::new(top).with_files(files.clone())));
    Owner { git, log: LogMemory::new(git), join: JoinMemory::new(git), snapshot: SnapshotMemory::new(), files }
}

impl LandOwner for Owner {
    type Land<'a> = land::Land<
        'a,
        GitMemory,
        LogMemory<'static, GitMemory>,
        GitMemory,
        LogMemory<'static, GitMemory>,
        JoinMemory<'static, GitMemory>,
        SnapshotMemory,
    >;

    fn land(&self) -> Self::Land<'_> {
        land::Land::new(self.git, &self.log, None, &self.join, &self.snapshot, &*self.files, &*self.files)
    }
}

wuji_api::contract_cases!(land_ops, fresh);
