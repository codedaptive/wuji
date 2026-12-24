// codechi:test zut
use git_memory::GitMemory;
use std::sync::Arc;
use system_memory::Memory;
use wuji_api::contract::JoinOwner;

struct Owner {
    git: GitMemory,
    files: Arc<Memory>,
}

fn fresh() -> Owner {
    let files = Arc::new(Memory::new());
    let git = GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" }).with_files(files.clone());
    Owner { git, files }
}

impl JoinOwner for Owner {
    type Join<'a> = join::Join<'a, GitMemory>;

    fn join(&self) -> Self::Join<'_> {
        join::Join::new(&self.git, &*self.files)
    }
}

fn git(owner: &Owner) -> &GitMemory {
    &owner.git
}

wuji_api::contract_cases!(join_ops, fresh, git);
