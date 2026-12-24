use std::path::PathBuf;

use wuji_api::{FileSystem, GitRepo};
use wuji_types::ConfigScope;

use super::decide_hooks_path_setting::decide_hooks_path_setting;
use super::decide_uninstall::decide_uninstall;
use super::git_hook_names::GIT_HOOK_NAMES;
use super::guard_config_path::guard_config_path;
use super::hooks_path_verdict::HooksPathVerdict;
use super::read_hook::read_hook;
use super::{read_guard_chain, GuardError, GuardRemoved, SharedHooksPath, SharedRemoval};

pub fn guard_uninstall<G: ?Sized + GitRepo>(git: &G, fs: &dyn FileSystem) -> Result<GuardRemoved, GuardError> {
    let setting = git.hooks_path_setting().map_err(GuardError::Git)?;
    let hooks_dir = git.hooks_path().map_err(GuardError::Git)?;
    let mut found = Vec::with_capacity(GIT_HOOK_NAMES.len());
    for name in GIT_HOOK_NAMES {
        let (_, state) = read_hook(fs, &hooks_dir, name)?;
        found.push((name, state));
    }
    let wuji = decide_uninstall(&found);
    let hooks_path = setting.as_ref().and_then(|s| match s.scope {
        ConfigScope::Local | ConfigScope::Worktree => Some(s.clone()),
        ConfigScope::System | ConfigScope::Global => None,
    });
    match decide_hooks_path_setting(setting) {
        HooksPathVerdict::Shared(s) => {
            return Ok(GuardRemoved {
                removed: vec![],
                chain: None,
                hooks_path: None,
                shared: Some(SharedRemoval {
                    setting: SharedHooksPath {
                        value: s.value.into(),
                        scope: s.scope,
                        origin: s.origin,
                        folder: hooks_dir,
                    },
                    hooks: wuji,
                }),
            });
        }
        HooksPathVerdict::Passes | HooksPathVerdict::Relative(_) => {}
    }
    let chain = match read_guard_chain(git, fs) {
        Err(GuardError::BadConfig { .. }) => None,
        other => other?,
    };
    for name in &wuji {
        remove_if_present(fs, hooks_dir.join(name))?;
    }
    remove_if_present(fs, guard_config_path(&git.common_dir().map_err(GuardError::Git)?))?;
    Ok(GuardRemoved { removed: wuji, chain, hooks_path, shared: None })
}

fn remove_if_present(fs: &dyn FileSystem, path: PathBuf) -> Result<(), GuardError> {
    match fs.remove_file(&path) {
        Ok(_) => Ok(()),
        Err(error) => Err(GuardError::Io { path, error }),
    }
}
