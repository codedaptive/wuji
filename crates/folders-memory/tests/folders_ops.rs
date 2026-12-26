// codechi:test zut
use folders_memory::FoldersMemory;
use folders_memory::FoldersMemoryAnswer as Answer;
use std::path::{Path, PathBuf};
use wuji_api::contract::{FolderRecordsOwner, FoldersOwner, RecordSeed, SeededRecords};
use wuji_types::{CheckoutRecord, FolderError, FolderKind, FolderRecord, Oid, PlanError, RecordError, RecordedBase};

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

impl FolderRecordsOwner for Owner {
    type Records<'a> = FoldersMemory;

    fn seeded(&self, seed: &RecordSeed) -> SeededRecords<FoldersMemory> {
        let folder = PathBuf::from("/seeded");
        let git_dir = folder.join(".git");
        let memory = FoldersMemory::new();
        for answer in answers(seed, &folder, &git_dir) {
            memory.set_answer(answer);
        }
        SeededRecords { records: memory, folder, git_dir }
    }
}

fn rewritten() -> Oid {
    Oid::parse("2222222222222222222222222222222222222222").unwrap()
}

fn not_a_folder(folder: &Path, reason: &str) -> FolderError {
    FolderError::NotAFolder { path: folder.into(), reason: reason.into() }
}

fn refused_partner(r: &FolderRecord, reason: &str) -> Vec<Answer> {
    let unchanged = RecordedBase { base: r.base.clone(), partners: vec![] };
    vec![
        Answer::ReadRecordedBase(Ok(Some(unchanged.clone()))),
        Answer::ReadRecordedBase(Ok(Some(unchanged))),
        Answer::RewriteRequestBase(Err(FolderError::Plan(PlanError { reason: reason.into() }))),
    ]
}

fn answers(seed: &RecordSeed, folder: &Path, git_dir: &Path) -> Vec<Answer> {
    match seed {
        RecordSeed::Missing => vec![
            Answer::ReadRecordedBase(Ok(None)),
            Answer::ReadRecordedBase(Ok(None)),
            Answer::ReadCheckoutRecord(Ok(None)),
            Answer::ReadCheckoutRecord(Ok(None)),
            Answer::RewriteRequestBase(Err(not_a_folder(folder, "a worktree with no Wuji folder record"))),
            Answer::RewriteCheckoutBase(Err(not_a_folder(folder, "a worktree with no Wuji checkout record"))),
        ],
        RecordSeed::Undecodable => vec![
            Answer::ReadRecordedBase(Err(FolderError::Record {
                path: git_dir.join("wuji-folder.json"),
                error: RecordError { reason: "missing key \"request\"".into() },
            })),
        ],
        RecordSeed::Folder(r) if r.request.as_deref() == Some("bad-zone") => {
            refused_partner(r, "zone name \".z\" starts with '.' or '-'")
        }
        RecordSeed::Folder(r) if r.request.as_deref() == Some("bad-request") => {
            refused_partner(r, "request name \"a..b\" holds \"..\"")
        }
        RecordSeed::Folder(r) => vec![
            Answer::ReadRecordedBase(Ok(Some(RecordedBase { base: r.base.clone(), partners: vec![] }))),
            Answer::ReadRecordedBase(Ok(Some(RecordedBase {
                base: match r.kind {
                    FolderKind::Request => rewritten(),
                    FolderKind::Zone | FolderKind::Attempt(_) => r.base.clone(),
                },
                partners: vec![],
            }))),
            Answer::ReadCheckoutRecord(Ok(None)),
            Answer::ReadCheckoutRecord(Ok(None)),
            Answer::RewriteRequestBase(match r.kind {
                FolderKind::Zone => Err(FolderError::ZoneFolder { path: folder.into(), zone: r.zone.clone() }),
                FolderKind::Attempt(k) => Err(FolderError::AttemptFolder { path: folder.into(), k }),
                FolderKind::Request => Ok(FolderRecord { base: rewritten(), ..r.clone() }),
            }),
            Answer::RewriteCheckoutBase(Err(FolderError::DifferentFolder { path: folder.into(), existing: r.clone() })),
        ],
        RecordSeed::Checkout(c) => vec![
            Answer::ReadRecordedBase(Ok(None)),
            Answer::ReadRecordedBase(Ok(None)),
            Answer::ReadCheckoutRecord(Ok(Some(c.clone()))),
            Answer::ReadCheckoutRecord(Ok(Some(CheckoutRecord { base: rewritten(), ..c.clone() }))),
            Answer::RewriteRequestBase(Err(FolderError::CheckoutFolder { path: folder.into() })),
            Answer::RewriteCheckoutBase(Ok(CheckoutRecord { base: rewritten(), ..c.clone() })),
        ],
    }
}

wuji_api::contract_cases!(folder_records, fresh);
