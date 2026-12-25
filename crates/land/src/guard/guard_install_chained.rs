use std::io::{self, ErrorKind};
use std::path::Path;

use wuji_api::{FileSystem, GitFolder, GitRepo};
use wuji_types::{GuardError, LandRefs};

use super::chain_hooks::chain_hooks;
use super::decide_config_write::decide_config_write;
use super::decide_hook_writes::decide_hook_writes;
use super::guard_config_path::guard_config_path;
use super::guard_config_text::guard_config_text;
use super::guard_hook_names::GUARD_HOOK_NAMES;
use super::guard_hook_script::guard_hook_script;
use super::read_hook::read_hook;
use super::read_optional::read_optional;
use super::rewrite_old_hooks_in::rewrite_old_hooks_in;

pub fn guard_install_chained<G: ?Sized + GitRepo + GitFolder>(
    git: &G,
    fs: &dyn FileSystem,
    refs: &LandRefs,
    chain: Option<&str>,
    protected: &[String],
) -> Result<(), GuardError> {
    let hooks_dir = git.hooks_path().map_err(GuardError::Git)?;
    let common = git.common_dir().map_err(GuardError::Git)?;
    let mut names = GUARD_HOOK_NAMES.to_vec();
    names.extend(chain_hooks(git, fs, chain)?);
    let hooks = names.iter().map(|name| read_hook(fs, &hooks_dir, name)).collect::<Result<Vec<_>, _>>()?;
    let writes = decide_hook_writes(&hooks, &names)?;
    let config = guard_config_path(&common);
    let text = guard_config_text(refs, chain, protected);
    if decide_config_write(read_optional(fs, &config)?.as_deref(), &text) {
        fs.write_whole(&config, text.as_bytes()).map_err(io_at(&config))?;
    }
    rewrite_old_hooks_in(fs, &hooks_dir)?;
    for (path, name) in writes {
        match name {
            Some(name) => fs.write_whole_executable(&path, guard_hook_script(name).as_bytes()).map_err(io_at(&path))?,
            None => make_runnable(fs, &path)?,
        }
    }
    Ok(())
}

fn make_runnable(fs: &dyn FileSystem, path: &Path) -> Result<(), GuardError> {
    if fs.runnable(path) {
        return Ok(());
    }
    let bytes = read_optional(fs, path)?.ok_or_else(|| io_at(path)(io::Error::from(ErrorKind::NotFound)))?;
    fs.write_whole_executable(path, &bytes).map_err(io_at(path))
}

fn io_at(path: &Path) -> impl FnOnce(io::Error) -> GuardError + '_ {
    move |error| GuardError::Io { path: path.to_path_buf(), error }
}
