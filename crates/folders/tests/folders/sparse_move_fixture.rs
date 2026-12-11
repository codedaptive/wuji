//! A request folder whose sparse paths leave out the receipt at the new tip.
use crate::support::{run, setup, write, Fixture};
use crate::FOLDERS_WAIT;
use folders::make_request_folder_waiting;
use gitio::Oid;
use std::path::PathBuf;

pub struct SparseMoveFixture {
    pub f: Fixture,
    pub folder: PathBuf,
    pub new: Oid,
}

impl SparseMoveFixture {
    pub fn new() -> Self {
        let f = Fixture::new();
        write(&f.repo.path, "kit/zone/receipts/result.json", b"new receipt\n");
        run(&f.git, &["add", "--", "kit/zone/receipts/result.json"]);
        run(&f.git, &["commit", "-m", "add receipt at new tip"]);
        let new = f.git.rev_parse("HEAD").unwrap().unwrap();
        run(&f.git, &["update-ref", "refs/heads/zone/red", f.head.as_str()]);
        let folder = f.repo.path.join("sparse-moving-folder");
        make_request_folder_waiting(&setup(&f.git, &folder), "red", "move", &[
            "kit/dependency".into(),
        ], FOLDERS_WAIT).unwrap();
        Self { f, folder, new }
    }
}
