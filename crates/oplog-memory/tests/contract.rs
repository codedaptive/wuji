// codechi:test zut
use oplog_memory::Memory;
use std::path::Path;
use wuji_api::contract::StoreOwner;
use wuji_api::{contract_cases, OplogStore};

struct Owner(Memory);

impl StoreOwner for Owner {
    fn store(&self) -> OplogStore<'_> {
        self.0.store()
    }
}

fn fresh() -> Owner {
    Owner(Memory::new(Path::new("common")))
}

fn write_log(owner: &Owner, bytes: &[u8]) {
    owner.0.set_log_bytes(bytes);
}

contract_cases!(op_log_file, fresh, write_log);
contract_cases!(lock_files, fresh);
contract_cases!(pid_probe, fresh);
contract_cases!(this_process, fresh);
contract_cases!(clock, fresh);
contract_cases!(entropy, fresh);
