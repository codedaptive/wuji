// codechi:test zit
use crate::support::Fixture;
use folders::Folders;
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use wuji_api::contract::FoldersOwner;

struct Owner {
    f: Fixture,
}

impl FoldersOwner for Owner {
    type Folders<'a> = Folders<'a, GitMemory, LogMemory<'static, GitMemory>>;

    fn folders(&self) -> Self::Folders<'_> {
        Folders::new(self.f.git, &self.f.log, &*self.f.files)
    }
}

fn fresh() -> Owner {
    Owner { f: Fixture::new() }
}

wuji_api::contract_cases!(folders_ops, fresh);
