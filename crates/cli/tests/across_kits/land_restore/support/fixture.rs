use gitio::Git;
use wuji_types::Oid;
use std::path::PathBuf;
use testkit::TestRepo;

pub struct Fixture { pub git: Git, pub common: PathBuf, pub source: Oid, pub(super) _repo: TestRepo }
