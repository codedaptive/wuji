// codechi:test zit
use crate::support::Fixture;
use folders::record::{encode_checkout_record, encode_folder_record, record_path, CheckoutRead};
use folders::Folders;
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use wuji_api::contract::{FolderRecordsOwner, FoldersOwner, RecordSeed, SeededRecords};
use wuji_api::{FileSystem, GitFolder, GitRepo};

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

impl FolderRecordsOwner for Owner {
    type Records<'a> = Folders<'a, GitMemory, LogMemory<'static, GitMemory>>;

    fn seeded(&self, seed: &RecordSeed) -> SeededRecords<Self::Records<'_>> {
        let folder = self.f.top.join("seeded");
        self.f.git.worktree_add(&folder, &self.f.head, None).unwrap();
        let git_dir = self.f.git.git_dir(&folder).unwrap();
        if let Some(text) = record_text(seed) {
            self.f.files.write_whole(&record_path(&git_dir), text.as_bytes()).unwrap();
        }
        SeededRecords { records: self.folders(), folder, git_dir }
    }
}

fn record_text(seed: &RecordSeed) -> Option<String> {
    match seed {
        RecordSeed::Missing => None,
        RecordSeed::Undecodable => Some("{\"kind\":\"request\"}\n".to_string()),
        RecordSeed::Folder(r) => Some(encode_folder_record(r)),
        RecordSeed::Checkout(c) => Some(encode_checkout_record(&CheckoutRead { record: c.clone(), volume: None })),
    }
}

wuji_api::contract_cases!(folder_records, fresh);
