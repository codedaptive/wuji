use std::fs::{self, File};
use std::path::Path;

use gitio::Git;

use super::chain_hooks::chain_hooks;
use super::decide_config_write::decide_config_write;
use super::decide_hook_writes::decide_hook_writes;
use super::guard_config_path::guard_config_path;
use super::guard_config_text::guard_config_text;
use super::guard_hook_names::GUARD_HOOK_NAMES;
use super::guard_hook_script::guard_hook_script;
use super::hook_mode::HOOK_MODE;
use super::read_hook::read_hook;
use super::read_optional::read_optional;
use super::rewrite_old_hooks_in::rewrite_old_hooks_in;
use super::set_exec_bits::set_exec_bits;
use super::write_replacing::write_replacing;
use super::GuardError;
use crate::LandRefs;

pub fn guard_install_chained(
    git: &Git,
    refs: &LandRefs,
    chain: Option<&str>,
    protected: &[String],
) -> Result<(), GuardError> {
    let hooks_dir = git.hooks_path().map_err(GuardError::Git)?;
    let common = git.common_dir().map_err(GuardError::Git)?;
    let mut names = GUARD_HOOK_NAMES.to_vec();
    names.extend(chain_hooks(git, chain)?);
    let hooks = names.iter().map(|name| read_hook(&hooks_dir, name)).collect::<Result<Vec<_>, _>>()?;
    let writes = decide_hook_writes(&hooks, &names)?;
    let config = guard_config_path(&common);
    let text = guard_config_text(refs, chain, protected);
    if decide_config_write(read_optional(&config)?.as_deref(), &text) {
        if let Some(folder) = config.parent() {
            create_dir_all(folder)?;
        }
        write_replacing(&config, text.as_bytes(), None)?;
    }
    rewrite_old_hooks_in(&hooks_dir)?;
    create_dir_all(&hooks_dir)?;
    for (path, name) in writes {
        match name {
            Some(name) => write_replacing(&path, guard_hook_script(name).as_bytes(), Some(HOOK_MODE))?,
            None => set_hook_mode(&path)?,
        }
    }
    Ok(())
}

/// Sets HOOK_MODE (on unix; Windows sets no mode) on the existing hook at `path` through an open handle, failing as
/// Io naming the hook.
fn set_hook_mode(path: &Path) -> Result<(), GuardError> {
    File::open(path)
        .and_then(|file| set_exec_bits(&file, HOOK_MODE))
        .map_err(|error| GuardError::Io { path: path.to_path_buf(), error })
}

/// fs::create_dir_all, failing as Io naming the folder.
fn create_dir_all(dir: &Path) -> Result<(), GuardError> {
    fs::create_dir_all(dir).map_err(|error| GuardError::Io { path: dir.to_path_buf(), error })
}
