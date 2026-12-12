use std::io::ErrorKind;
use std::path::PathBuf;

use gitio::{ConfigScope, Git};

use super::decide_hooks_path_setting::decide_hooks_path_setting;
use super::decide_uninstall::decide_uninstall;
use super::git_hook_names::GIT_HOOK_NAMES;
use super::guard_config_path::guard_config_path;
use super::hooks_path_verdict::HooksPathVerdict;
use super::read_hook::read_hook;
use super::{read_guard_chain, GuardError, GuardRemoved, SharedHooksPath, SharedRemoval};

pub fn guard_uninstall(git: &Git) -> Result<GuardRemoved, GuardError> {
    let setting = git.hooks_path_setting().map_err(GuardError::Git)?;
    let hooks_dir = git.hooks_path().map_err(GuardError::Git)?;
    let mut found = Vec::with_capacity(GIT_HOOK_NAMES.len());
    for name in GIT_HOOK_NAMES {
        let (_, state) = read_hook(&hooks_dir, name)?;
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
    let chain = match read_guard_chain(git) {
        Err(GuardError::BadConfig { .. }) => None,
        other => other?,
    };
    for name in &wuji {
        remove_if_present(hooks_dir.join(name))?;
    }
    remove_if_present(guard_config_path(&git.common_dir().map_err(GuardError::Git)?))?;
    Ok(GuardRemoved { removed: wuji, chain, hooks_path, shared: None })
}

fn remove_if_present(path: PathBuf) -> Result<(), GuardError> {
    match std::fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(GuardError::Io { path, error }),
    }
}
