use std::ffi::{OsStr, OsString};
#[cfg(unix)]
use std::fs::{self, File};
#[cfg(unix)]
use std::io::Write;
use std::io::{self, ErrorKind};
use std::path::Path;
use std::process::ExitStatus;
#[cfg(unix)]
use std::process::{Command, Stdio};

#[cfg(unix)]
use super::AGENT_BRIEF;
#[cfg(unix)]
use crate::world::world_env;
use crate::world::{Ran, World};

pub fn agent_session(world: &World, cwd: &Path, env: &[(OsString, OsString)], command: &OsStr, transcript: &Path) -> Ran {
    match session(world, cwd, env, command, transcript) {
        Ok(status) => {
            #[cfg(unix)]
            let signal = std::os::unix::process::ExitStatusExt::signal(&status);
            #[cfg(not(unix))]
            let signal = None;
            Ran { code: status.code(), signal, stdout: String::new(), stderr: String::new() }
        }
        Err(error) => Ran::from_error("the agent", error),
    }
}

#[cfg(unix)]
fn session(
    world: &World,
    cwd: &Path,
    env: &[(OsString, OsString)],
    command: &OsStr,
    transcript: &Path,
) -> io::Result<ExitStatus> {
    if let Some(folder) = transcript.parent() {
        fs::create_dir_all(folder)?;
    }
    let out = File::create(transcript)?;
    let mut child = Command::new("sh")
        .arg("-c")
        .arg(command)
        .current_dir(cwd)
        .envs(world_env(&world.root, world.tmp.path(), &world.path).into_iter().filter(|(key, _)| key != "HOME" && key != "USERPROFILE"))
        .envs(env.iter().cloned())
        .env_remove("ACCEPT_DRIVE")
        .stdin(Stdio::piped())
        .stderr(out.try_clone()?)
        .stdout(out)
        .spawn()?;
    let fed = child.stdin.take().map_or(Ok(()), |mut stdin| stdin.write_all(AGENT_BRIEF.as_bytes()));
    let status = child.wait()?;
    match fed {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => Err(error),
        _ => Ok(status),
    }
}

#[cfg(not(unix))]
fn session(
    _world: &World,
    _cwd: &Path,
    _env: &[(OsString, OsString)],
    _command: &OsStr,
    _transcript: &Path,
) -> io::Result<ExitStatus> {
    Err(io::Error::new(ErrorKind::Unsupported, "the agent command runs through sh -c: Unix only"))
}
