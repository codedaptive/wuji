// codechi:test zut
use git_memory::GitMemory;
use join_memory::JoinMemory;
use wuji_api::contract::JoinOwner;

struct Owner {
    git: GitMemory,
}

impl JoinOwner for Owner {
    type Join<'a> = JoinMemory<'a, GitMemory>;

    fn join(&self) -> Self::Join<'_> {
        JoinMemory::new(&self.git)
    }
}

fn fresh() -> Owner {
    Owner { git: GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" }) }
}

fn git(owner: &Owner) -> &GitMemory {
    &owner.git
}

wuji_api::contract_cases!(join_ops, fresh, git);
