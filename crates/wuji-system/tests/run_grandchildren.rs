// codechi:test zit
#[cfg(any(unix, windows))]
mod support;

#[cfg(unix)]
#[test]
fn run_ends_a_timed_out_programs_grandchildren() {
    use std::{fs, path::Path, thread, time::Duration, time::Instant};
    use wuji_api::Runner;
    use wuji_types::ChildExit;

    let owner = support::Owner::fresh();
    let pid_file = owner.root.join("pid");
    let argv: [std::ffi::OsString; 3] =
        ["-c".into(), "sleep 30 & echo $! > \"$0\"; wait".into(), pid_file.clone().into()];
    let limit = Duration::from_secs(1);
    let exit = owner.system.run(Path::new("/bin/sh"), &argv, &owner.root, limit).unwrap();
    assert!(matches!(exit, ChildExit::TimedOut { limit: told, .. } if told == limit), "{exit:?}");

    let pid: i32 = fs::read_to_string(&pid_file).unwrap().trim().parse().unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    let mut ended = process_is_gone(pid);
    while !ended && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
        ended = process_is_gone(pid);
    }
    if !ended {
        // SAFETY: kill takes two integers and touches no memory of this process.
        unsafe { libc::kill(pid, libc::SIGKILL) };
    }
    assert!(ended, "grandchild {pid} outlived the timed-out program");
}

#[cfg(unix)]
fn process_is_gone(pid: i32) -> bool {
    #[cfg(target_os = "linux")]
    match std::fs::read_to_string(format!("/proc/{pid}/stat")) {
        Ok(stat) if stat.rsplit_once(')').and_then(|(_, rest)| rest.trim_start().chars().next()) == Some('Z') => return true,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return true,
        _ => {}
    }
    // SAFETY: kill takes two integers and touches no memory of this process; signal 0 only asks.
    let answer = unsafe { libc::kill(pid, 0) };
    answer == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
}

#[cfg(windows)]
#[test]
fn run_ends_a_timed_out_programs_grandchildren_on_windows() {
    use std::{fs, path::Path, thread, time::Duration, time::Instant};
    use wuji_api::Runner;
    use wuji_types::ChildExit;

    let owner = support::Owner::fresh();
    let pid_file = owner.root.join("pid");
    let script = format!(
        "$child = Start-Process -FilePath powershell.exe -PassThru -WindowStyle Hidden \
         -WorkingDirectory ([IO.Path]::GetTempPath()) \
         -ArgumentList '-NoProfile','-Command','Start-Sleep','-Seconds','30'; \
         [IO.File]::WriteAllText('{}', [string]$child.Id); Start-Sleep -Seconds 30",
        pid_file.to_str().unwrap().replace('\'', "''"),
    );
    let argv: [std::ffi::OsString; 3] = ["-NoProfile".into(), "-Command".into(), script.into()];
    let limit = Duration::from_secs(3);
    let exit = owner.system.run(Path::new("powershell.exe"), &argv, &owner.root, limit).unwrap();
    assert!(matches!(exit, ChildExit::TimedOut { limit: told, .. } if told == limit), "{exit:?}");

    let pid: u32 = fs::read_to_string(&pid_file).unwrap().trim().parse().unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut ended = process_has_ended(pid);
    while !ended && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(10));
        ended = process_has_ended(pid);
    }
    assert!(ended, "grandchild {pid} outlived the timed-out program");
}

#[cfg(windows)]
fn process_has_ended(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::{GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION};

    const STILL_ACTIVE: u32 = 259;

    // SAFETY: plain integers in; the handle returned, if any, is closed below.
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return true;
    }
    let mut code = 0u32;
    // SAFETY: `process` is the open handle from above, with the query right the call needs; `code` is a live u32 it
    // writes.
    let ok = unsafe { GetExitCodeProcess(process, &mut code) };
    let error = std::io::Error::last_os_error();
    // SAFETY: `process` is open, ours, and not used after this call.
    unsafe { CloseHandle(process) };
    assert_ne!(ok, 0, "GetExitCodeProcess: {error}");
    code != STILL_ACTIVE
}
