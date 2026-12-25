// codechi:test zut
use land_memory::LandMemory;
use wuji_api::contract::LandOwner;

struct Owner;

impl LandOwner for Owner {
    type Land<'a> = LandMemory;

    fn land(&self) -> LandMemory {
        LandMemory::new()
    }
}

fn fresh() -> Owner {
    Owner
}

wuji_api::contract_cases!(land_ops, fresh);
