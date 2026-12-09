//! sweep_set_aside: deletes the folders teardowns set aside and did not finish deleting (SPEC-folders WO-folders-5,
//! WO-folders-8 "Set aside").
//! No unit test: it reads the op log and deletes files. The set-aside ZITs in tests/folders/ cover a folder whose
//! deletion was cut short deleted by it, and one whose op is open left alone.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use oplog::open_intent;

use super::SetAsideSwept;
use crate::teardown::{delete_set_aside, read_set_aside_record, set_aside_path, SetAsideLeft};

/// For each file under `<common>/wuji/set-aside/` (set_aside_file's folder), in name order: a file it cannot read
/// or decode, or whose set-aside path is not set_aside_path(its folder, its file name), is left, named, with why;
/// one whose op still has an open intent (oplog open_intent with the file's op
/// id) is left alone and not named; an error reading the op log leaves the file, named, with why. Otherwise the
/// set-aside folder and its file are deleted (delete_set_aside): `deleted` gets the folder's path, a folder already
/// gone only drops its file, and a deletion that fails leaves the folder, named, with why. No such folder is an
/// empty answer; one it cannot list is left, named, with why. Takes no lock.
pub fn sweep_set_aside(common: &Path) -> SetAsideSwept {
    let mut swept = SetAsideSwept::default();
    let dir = common.join("wuji").join("set-aside");
    let listed = std::fs::read_dir(&dir).and_then(|entries| {
        entries.map(|entry| entry.map(|e| e.path())).collect::<Result<Vec<PathBuf>, _>>()
    });
    let mut files = match listed {
        Ok(files) => files,
        Err(e) if e.kind() == ErrorKind::NotFound => return swept,
        Err(e) => {
            swept.left.push(SetAsideLeft {
                path: dir,
                why: e.to_string(),
            });
            return swept;
        }
    };
    files.sort();
    for file in files {
        sweep_file(common, file, &mut swept);
    }
    swept
}

/// One set-aside `file`'s turn, as sweep_set_aside says, added to `swept`.
fn sweep_file(common: &Path, file: PathBuf, swept: &mut SetAsideSwept) {
    let record = match read_set_aside_record(&file) {
        Ok(record) => record,
        Err(why) => return swept.left.push(SetAsideLeft { path: file, why }),
    };
    // Only the path the teardown chose is ever deleted: a file naming any other path is left, so no file in this
    // folder can have the sweep delete a folder of its choosing.
    let name = file.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    if record.set_aside != set_aside_path(&record.folder, name) {
        let why = format!("its set-aside path {} is not the one its name gives", record.set_aside.display());
        return swept.left.push(SetAsideLeft { path: file, why });
    }
    match open_intent(common, &record.op_id) {
        Ok(Some(_)) => {}
        Err(e) => swept.left.push(SetAsideLeft {
            path: file,
            why: e.to_string(),
        }),
        Ok(None) => match delete_set_aside(&record.set_aside, &file) {
            Ok(true) => swept.deleted.push(record.set_aside),
            Ok(false) => {}
            Err(why) => swept.left.push(SetAsideLeft {
                path: record.set_aside,
                why,
            }),
        },
    }
}
