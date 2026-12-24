// codechi:test zut
use git_memory::GitMemory;
use snapshot_memory::SnapshotMemory;
use wuji_api::contract::SnapshotOwner;

struct Owner {
    git: GitMemory,
}

impl SnapshotOwner for Owner {
    type Snapshot<'a> = SnapshotMemory;

    fn snapshot(&self) -> Self::Snapshot<'_> {
        SnapshotMemory::new()
    }
}

fn fresh() -> Owner {
    Owner { git: GitMemory::new(if cfg!(windows) { r"C:\repo" } else { "/repo" }) }
}

fn git(owner: &Owner) -> &GitMemory {
    &owner.git
}

wuji_api::contract_cases!(snapshot_ops, fresh, git);
