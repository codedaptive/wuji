// codechi:test zut
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use std::sync::Arc;
use system_memory::Memory;
use wuji_api::contract::JoinOwner;

struct Owner {
    git: &'static GitMemory,
    log: LogMemory<'static, GitMemory>,
    files: Arc<Memory>,
}

fn fresh() -> Owner {
    let files = Arc::new(Memory::new());
    let top = if cfg!(windows) { r"C:\repo" } else { "/repo" };
    let git: &'static GitMemory = Box::leak(Box::new(GitMemory::new(top).with_files(files.clone())));
    Owner { git, log: LogMemory::new(git), files }
}

impl JoinOwner for Owner {
    type Join<'a> = join::Join<'a, GitMemory, LogMemory<'static, GitMemory>>;

    fn join(&self) -> Self::Join<'_> {
        join::Join::new(self.git, &self.log, &*self.files)
    }
}

fn git(owner: &Owner) -> &GitMemory {
    owner.git
}

wuji_api::contract_cases!(join_ops, fresh, git);
