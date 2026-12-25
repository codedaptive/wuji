// codechi:test zut
use folders_memory::FoldersMemory;
use wuji_api::contract::FoldersOwner;

struct Owner;

impl FoldersOwner for Owner {
    type Folders<'a> = FoldersMemory;

    fn folders(&self) -> Self::Folders<'_> {
        FoldersMemory::new()
    }
}

fn fresh() -> Owner {
    Owner
}

wuji_api::contract_cases!(folders_ops, fresh);
