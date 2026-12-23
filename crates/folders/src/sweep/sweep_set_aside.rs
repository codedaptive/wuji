use std::path::PathBuf;

use wuji_api::{FileSystem, GitRepo, LogOps};

use super::SetAsideSwept;
use crate::make::FolderError;
use crate::teardown::{delete_set_aside, read_set_aside_record, set_aside_path, SetAsideLeft};

pub fn sweep_set_aside<G: GitRepo + ?Sized, L: LogOps + ?Sized>(
    git: &G,
    log: &L,
    fs: &dyn FileSystem,
) -> Result<SetAsideSwept, FolderError> {
    let common = git.common_dir().map_err(FolderError::Git)?;
    let mut swept = SetAsideSwept::default();
    let dir = common.join("wuji").join("set-aside");
    let names = match fs.list(&dir) {
        Ok(Some(names)) => names,
        Ok(None) => return Ok(swept),
        Err(e) => {
            swept.left.push(SetAsideLeft {
                path: dir,
                why: e.to_string(),
            });
            return Ok(swept);
        }
    };
    for name in names {
        sweep_file(log, fs, dir.join(name), &mut swept);
    }
    Ok(swept)
}

fn sweep_file<L: LogOps + ?Sized>(log: &L, fs: &dyn FileSystem, file: PathBuf, swept: &mut SetAsideSwept) {
    let record = match read_set_aside_record(fs, &file) {
        Ok(record) => record,
        Err(why) => return swept.left.push(SetAsideLeft { path: file, why }),
    };
    let name = file.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    if record.set_aside != set_aside_path(&record.folder, name) {
        let why = format!("its set-aside path {} is not the one its name gives", record.set_aside.display());
        return swept.left.push(SetAsideLeft { path: file, why });
    }
    match log.open_intent(&record.op_id) {
        Ok(Some(_)) => {}
        Err(e) => swept.left.push(SetAsideLeft {
            path: file,
            why: e.to_string(),
        }),
        Ok(None) => match delete_set_aside(fs, &record.set_aside, &file) {
            Ok(true) => swept.deleted.push(record.set_aside),
            Ok(false) => {}
            Err(why) => swept.left.push(SetAsideLeft {
                path: record.set_aside,
                why,
            }),
        },
    }
}
