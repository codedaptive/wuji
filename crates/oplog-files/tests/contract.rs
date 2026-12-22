// codechi:test zit
mod support;
use support::Owner;
use std::fs;
use wuji_api::{contract::StoreOwner, OplogStore};

impl StoreOwner for Owner {
    fn store(&self) -> OplogStore<'_> {
        self.files.store()
    }
}

fn fresh() -> Owner {
    Owner::fresh()
}

fn write_log(owner: &Owner, bytes: &[u8]) {
    let path = oplog_files::oplog_path(&owner.common);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

wuji_api::contract_cases!(op_log_file, fresh, write_log);
wuji_api::contract_cases!(lock_files, fresh);
wuji_api::contract_cases!(pid_probe, fresh);
wuji_api::contract_cases!(this_process, fresh);
wuji_api::contract_cases!(clock, fresh);
wuji_api::contract_cases!(entropy, fresh);
