use wuji_api::{FileSystem, GitRepo};
use crate::decide_put_back::decide_put_back;
use crate::put_back_step::PutBackStep;
use crate::read_resolution::read_resolution;
use crate::resolution::resolution_pairs_of::resolution_pairs_of;
use crate::resolution::resolution_path::resolution_path;
use crate::write_resolution::write_resolution;
use wuji_types::{ResolutionsPutBack, JoinRunError, ValuedRecord};

pub fn put_back_resolutions<G: ?Sized + GitRepo>(
    git: &G,
    fs: &dyn FileSystem,
    op: &ValuedRecord,
) -> Result<ResolutionsPutBack, JoinRunError> {
    let pairs = resolution_pairs_of(op)?;
    let mut answer = ResolutionsPutBack::default();
    if pairs.is_empty() {
        return Ok(answer);
    }
    let common = git.common_dir().map_err(JoinRunError::Git)?;
    for pair in pairs {
        match decide_put_back(&pair, read_resolution(fs, &common, &pair.key).as_ref()) {
            PutBackStep::SetTo(before) => {
                write_resolution(fs, &common, &pair.key, &before)?;
                answer.put_back.push(pair.key);
            }
            PutBackStep::Remove => {
                let path = resolution_path(&common, &pair.key);
                match fs.remove_file(&path) {
                    Ok(_) => answer.put_back.push(pair.key),
                    Err(source) => return Err(JoinRunError::StateWrite { path, source }),
                }
            }
            PutBackStep::Kept => answer.kept.push(pair.key),
            PutBackStep::Back => {}
        }
    }
    Ok(answer)
}
