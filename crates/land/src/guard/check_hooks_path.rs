use std::path::PathBuf;

use wuji_api::GitRepo;

use super::decide_hooks_path_setting::decide_hooks_path_setting;
use super::hooks_path_verdict::HooksPathVerdict;
use super::HooksPathError;

pub fn check_hooks_path<G: ?Sized + GitRepo>(git: &G) -> Result<(), HooksPathError> {
    match decide_hooks_path_setting(git.hooks_path_setting().map_err(HooksPathError::Git)?) {
        HooksPathVerdict::Passes => Ok(()),
        HooksPathVerdict::Relative(value) => Err(HooksPathError::Relative { value }),
        HooksPathVerdict::Shared(setting) => Err(HooksPathError::Shared {
            value: PathBuf::from(setting.value),
            scope: setting.scope,
            origin: setting.origin,
            folder: git.hooks_path().map_err(HooksPathError::Git)?,
        }),
    }
}
