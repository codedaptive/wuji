// codechi:test zut
use crate::seeded::{line, movement, record};
use crate::support::StandIns;
use oplog::{encode_marked_record, read_op_log_in};
use wuji_api::{GitRefs, OplogStore};
use wuji_types::{open_intents, ApplyOutcome, Oid, OpPhase::*, OplogError, RenameError};

const OLD: &str = "refs/mortar/zone/a";
const NEW: &str = "refs/wuji/zone/a";
const BACKUP: &str = "refs/mortar-backup/b";
const MOVED: &str = "refs/wuji-backup/b";

#[test]
fn move_old_refs_in() {
    let f = StandIns::new();
    let store = f.memory.store();
    let a = f.commit(&[], "a");
    let b = f.commit(&[], "b");
    let zero = Oid::parse(&"0".repeat(40)).unwrap();
    f.memory.set_host_name(Err("unavailable".into()));
    assert_eq!(oplog::move_old_refs_in(&f.git, store, "ccwuji").unwrap(), None);
    f.set_ref(OLD, &a);
    f.set_ref(BACKUP, &b);
    let folder = std::path::PathBuf::from("mortar");
    assert!(matches!(oplog::move_old_refs_in(&f.git, OplogStore { old_folder_left: Some(folder.as_path()), ..store }, "ccwuji"),
        Err(RenameError::FolderNotMoved { old }) if old == folder));
    assert_eq!(f.memory.log_bytes(), None);
    assert!(f.memory.lock_files().is_empty());
    f.memory.set_host_name(Ok("host".into()));
    let Some(ApplyOutcome::Done(done)) = oplog::move_old_refs_in(&f.git, store, "ccwuji").unwrap() else {
        panic!("expected one rename");
    };
    assert_eq!((done.kind.as_str(), done.actor.as_str()), ("rename-refs", "ccwuji"));
    assert_eq!(done.moves, [movement(NEW, None, &a), movement(OLD, Some(&a), &zero),
        movement(MOVED, None, &b), movement(BACKUP, Some(&b), &zero)]);
    assert_eq!(oplog::move_old_refs_in(&f.git, store, "ccwuji").unwrap(), None);
    let records = read_op_log_in(store).unwrap().records;
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].phase, Intent);
    assert_eq!(records[1], done);
    for (name, expected) in [(NEW, Some(a)), (MOVED, Some(b)), (OLD, None), (BACKUP, None)] {
        assert_eq!(f.git.read_ref(name).unwrap(), expected, "{name}");
    }
}

#[test]
fn rename_kill_repeat_settles_only_rename_intents() {
    let f = StandIns::new();
    let store = f.memory.store();
    let a = f.commit(&[], "a");
    let zero = Oid::parse(&"0".repeat(40)).unwrap();
    let planned = [movement(NEW, None, &a), movement(OLD, Some(&a), &zero)];
    let killed = record("killed", "rename-refs", Intent, &planned);
    let log = line("join", Intent, &[]) + &encode_marked_record(&killed, &[], None) + "\n";
    f.memory.set_log_bytes(log.as_bytes());
    f.set_ref(OLD, &a);
    assert!(matches!(oplog::move_old_refs_in(&f.git, store, "ccwuji"), Ok(Some(ApplyOutcome::Done(_)))));
    let records = read_op_log_in(store).unwrap().records;
    assert_eq!(records.len(), 5);
    assert_eq!((records[2].op_id.as_str(), records[2].phase), ("killed", Failed));
    assert_eq!((records[3].phase, records[4].phase), (Intent, Done));
    assert_eq!(open_intents(&records), [&records[0]]);
    f.set_ref(OLD, &a);
    f.memory.set_log_bytes(log.as_bytes());
    assert!(matches!(oplog::move_old_refs_in(&f.git, store, "ccwuji"),
        Err(RenameError::Oplog(OplogError::Mixed { op_id, refs, .. })) if op_id == "killed" && refs[0].0.refname == NEW));
    assert_eq!(f.memory.log_bytes(), Some(log.into_bytes()));
    assert_eq!(f.git.read_ref(OLD).unwrap(), Some(a));
}
