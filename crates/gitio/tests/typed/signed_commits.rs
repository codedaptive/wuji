// codechi:test zit
use wuji_api::{GitFolder, GitObjects, GitRepo};
use crate::fixture::{commit, repo, set_ref, tree};
use crate::support::raw_opts;
use std::{
    fs,
    io::{self, ErrorKind, Read, Write},
    panic::{catch_unwind, resume_unwind, AssertUnwindSafe},
    path::Path,
    process::{Child, Command, Output, Stdio},
    sync::{Arc, Mutex},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use testkit::{raw_git, test_child};
use wuji_types::{HookedCommitOutcome, SigningFailed};

const BOUND: Duration = Duration::from_secs(60);
const GRACE: Duration = Duration::from_secs(1);
const POLL: Duration = Duration::from_millis(50);

fn drain(mut pipe: impl Read + Send + 'static) -> (JoinHandle<io::Result<()>>, Arc<Mutex<Vec<u8>>>) {
    let bytes = Arc::new(Mutex::new(Vec::new()));
    let kept = Arc::clone(&bytes);
    let reader = thread::spawn(move || {
        let mut chunk = [0; 4096];
        loop {
            match pipe.read(&mut chunk) {
                Ok(0) => return Ok(()),
                Ok(count) => kept.lock().unwrap().extend_from_slice(&chunk[..count]),
                Err(error) if error.kind() == ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        }
    });
    (reader, bytes)
}

fn drained_within_grace(readers: [&JoinHandle<io::Result<()>>; 2]) -> bool {
    let grace_end = Instant::now() + GRACE;
    while !readers.iter().all(|reader| reader.is_finished()) {
        if Instant::now() >= grace_end {
            return false;
        }
        thread::sleep(POLL);
    }
    true
}

fn reaped_within_grace(child: &mut Child) -> String {
    let grace_end = Instant::now() + GRACE;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.to_string(),
            Ok(None) if Instant::now() >= grace_end => {
                return format!("not exited within {}ms", GRACE.as_millis());
            }
            Ok(None) => thread::sleep(POLL),
            Err(error) => return format!("try_wait failed: {error}"),
        }
    }
}

fn bounded_output(command: &mut Command, bound: Duration, overrun: &str) -> io::Result<Output> {
    let mut child = command.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    let deadline = Instant::now() + bound;
    let (stdout_reader, stdout) = drain(child.stdout.take().unwrap());
    let (stderr_reader, stderr) = drain(child.stderr.take().unwrap());
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if Instant::now() >= deadline {
            let exited = match child.try_wait() {
                Ok(None) => "no".to_owned(),
                Ok(Some(status)) => status.to_string(),
                Err(error) => format!("try_wait failed: {error}"),
            };
            let kill = child.kill().map_or_else(|error| error.to_string(), |()| "ok".to_owned());
            let reaped = reaped_within_grace(&mut child);
            drained_within_grace([&stdout_reader, &stderr_reader]);
            let stdout_eof = if stdout_reader.is_finished() { "yes" } else { "no" };
            let stderr_eof = if stderr_reader.is_finished() { "yes" } else { "no" };
            panic!(
                "{overrun} within {}ms\nexited before kill: {exited}\nkill: {kill}\nreaped: {reaped}\nstdout eof: {stdout_eof}\nstderr eof: {stderr_eof}\nstdout: {}\nstderr: {}",
                bound.as_millis(),
                String::from_utf8_lossy(&stdout.lock().unwrap()),
                String::from_utf8_lossy(&stderr.lock().unwrap()),
            );
        }
        thread::sleep(POLL);
    };
    if !drained_within_grace([&stdout_reader, &stderr_reader]) {
        return Err(io::Error::other(format!(
            "pipe stayed open after the child exited ({status})\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&stdout.lock().unwrap()),
            String::from_utf8_lossy(&stderr.lock().unwrap()),
        )));
    }
    stdout_reader.join().unwrap()?;
    stderr_reader.join().unwrap()?;
    let stdout = std::mem::take(&mut *stdout.lock().unwrap());
    let stderr = std::mem::take(&mut *stderr.lock().unwrap());
    Ok(Output { status, stdout, stderr })
}

fn keygen(key: &Path) -> Command {
    let mut command = Command::new("ssh-keygen");
    command.args(["-t", "ed25519", "-N", "", "-q", "-f"]).arg(key);
    command
}

fn probe(command: impl FnOnce(&Path) -> Command, bound: Duration, overrun: &str) -> Option<String> {
    let folder = testkit::TestRepo::new().unwrap();
    let key = folder.path.join("probe");
    let mut command = command(&key);
    let answer = catch_unwind(AssertUnwindSafe(|| bounded_output(&mut command, bound, overrun)));
    let generated = key.with_extension("pub").exists();
    let cleanup = folder.close();
    let close = cleanup.as_ref().map_or_else(|error| error.to_string(), |_| "ok".to_owned());
    match answer {
        Err(payload) => {
            let message = payload.downcast::<String>().unwrap_or_else(|other| resume_unwind(other));
            if !message.starts_with(overrun) {
                resume_unwind(message);
            }
            Some(format!("signed_commits skipped: {message}\nclose: {close}"))
        }
        Ok(Err(error)) if error.kind() == ErrorKind::NotFound =>
            panic!("ssh-keygen is not installed: signed_commits needs it\nclose: {close}"),
        Ok(Err(error)) => panic!("ssh-keygen could not start: {error}\nclose: {close}"),
        Ok(Ok(output)) => {
            assert!(
                output.status.success() && generated,
                "ssh-keygen could not generate a key ({})\nstdout: {}\nstderr: {}\nclose: {close}",
                output.status,
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr),
            );
            cleanup.unwrap();
            None
        }
    }
}

fn signing_cases(test: &str, form: &str, command: impl FnOnce(&Path) -> Command, bound: Duration) {
    let environment = ["HOME", "USERPROFILE", "TMP", "TEMP", "PATH"].map(|name| format!("{name}={}",
        std::env::var_os(name).map_or_else(|| "<unset>".to_owned(), |value| value.to_string_lossy().into_owned())));
    let probe_overrun = format!("ssh-keygen did not answer ({})", environment.join(", "));
    if let Some(skip) = probe(command, bound, &probe_overrun) {
        panic!("NOT RUN signed_commits::{test}: ssh-keygen probe overran\n{skip}");
    }
    let mut failed = Vec::new();
    for name in ["signed", "unset", "missing-key"] {
        let result = catch_unwind(|| {
            let home = repo();
            let output = bounded_output(test_child("signed_commits::worker").unwrap()
                .env("HOME", &home.path)
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env("GIT_CONFIG_GLOBAL", "/dev/null")
                .env("GIT_AUTHOR_NAME", "Wuji Test")
                .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
                .env("GIT_COMMITTER_NAME", "Wuji Test")
                .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
                .env_remove("SSH_AUTH_SOCK")
                .env_remove("GPG_AGENT_INFO")
                .env("SIGNING_CASE", name)
                .env("SIGNING_FORM", form), BOUND, "signed_commits worker did not finish").unwrap();
            assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr));
            assert!(String::from_utf8_lossy(&output.stdout).contains("test result: ok. 1 passed; 0 failed;"),
                "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        });
        if result.is_err() { failed.push(name); } else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
    writeln!(io::stderr(), "RAN signed_commits::{test}: signed, unset, missing-key").unwrap();
}

#[test]
fn commit_tree_signing() { signing_cases("commit_tree_signing", "tree", keygen, BOUND); }

#[test]
fn commit_with_hooks_signing() { signing_cases("commit_with_hooks_signing", "hooks", keygen, BOUND); }

#[test]
fn signing_cases_overrun() {
    let payload = catch_unwind(|| signing_cases(
        "signing_cases_overrun",
        "tree",
        |_| test_child("signed_commits::never_finishes").unwrap(),
        Duration::from_secs(5),
    )).expect_err("signing_cases returned after a probe overrun, so the case loop and the RAN write were reached");
    let message = *payload.downcast::<String>().unwrap();
    assert!(message.starts_with("NOT RUN signed_commits::signing_cases_overrun: ssh-keygen probe overran\nsigned_commits skipped: ssh-keygen did not answer ("), "{message}");
    assert!(message.contains(") within 5000ms\n"), "{message}");
    assert!(message.contains("worker parked"), "{message}");
    assert!(message.contains("\nkill: ok\n"), "{message}");
    assert!(message.contains("\nexited before kill: no\n"), "{message}");
    assert!(message.contains("\nreaped: "), "{message}");
    assert!(!message.contains("\nreaped: not exited"), "{message}");
    assert!(!message.contains("\nreaped: try_wait failed"), "{message}");
    let reaped = message.split("\nreaped: ").nth(1).unwrap_or_default();
    assert!(["signal: ", "exit status: ", "exit code: "].iter().any(|form| reaped.starts_with(form)), "{message}");
    assert!(message.ends_with("\nclose: ok"), "{message}");
}

fn probe_failure(command: fn(&Path) -> Command) -> String {
    let payload = catch_unwind(|| probe(command, BOUND, "x")).unwrap_err();
    match payload.downcast::<String>() {
        Ok(message) => *message,
        Err(other) => (*other.downcast::<&str>().unwrap()).to_owned(),
    }
}

#[test]
#[ignore = "subprocess worker"]
fn writes_key_then_fails() {
    let key = std::env::var_os("PROBE_KEY").unwrap();
    fs::write(Path::new(&key).with_extension("pub"), b"test key").unwrap();
    std::process::exit(1);
}

#[test]
#[ignore = "subprocess worker"]
fn exits_without_key() { std::process::exit(1); }

#[test]
fn probe_cases() {
    let rows: [(&str, fn()); 5] = [
        ("overrun", || {
            let line = probe(
                |_| test_child("signed_commits::never_finishes").unwrap(),
                Duration::from_secs(5),
                "probe did not answer",
            ).unwrap();
            assert!(line.starts_with("signed_commits skipped: probe did not answer within 5000ms\n"), "{line}");
            assert!(line.contains("worker parked"), "{line}");
            assert!(line.contains("\nkill: ok\n"), "{line}");
            assert!(line.contains("\nexited before kill: no\n"), "{line}");
            assert!(line.contains("\nreaped: "), "{line}");
            assert!(!line.contains("\nreaped: not exited"), "{line}");
            assert!(!line.contains("\nreaped: try_wait failed"), "{line}");
            let reaped = line.split("\nreaped: ").nth(1).unwrap_or_default();
            assert!(["signal: ", "exit status: ", "exit code: "].iter().any(|form| reaped.starts_with(form)), "{line}");
            assert!(line.ends_with("\nclose: ok"), "{line}");
        }),
        ("not found", || {
            let message = probe_failure(|_| Command::new("wuji-no-such-program"));
            assert!(message.starts_with("ssh-keygen is not installed: signed_commits needs it\n"), "{message}");
            assert!(message.ends_with("\nclose: ok"), "{message}");
        }),
        ("failed generation", || {
            let message = probe_failure(|_| test_child("signed_commits::exits_without_key").unwrap());
            assert!(message.contains("ssh-keygen could not generate a key ("), "{message}");
            assert!(message.contains(": 1)"), "{message}");
        }),
        ("failed with key", || {
            let message = probe_failure(|key| {
                let mut command = test_child("signed_commits::writes_key_then_fails").unwrap();
                command.env("PROBE_KEY", key);
                command
            });
            assert!(message.contains("ssh-keygen could not generate a key ("), "{message}");
            assert!(message.contains(": 1)"), "{message}");
        }),
        ("no key", || {
            let message = probe_failure(|_| test_child("signed_commits::holds_pipe").unwrap());
            assert!(message.contains("ssh-keygen could not generate a key ("), "{message}");
            assert!(message.contains(": 0)"), "{message}");
        }),
    ];
    let mut failed = Vec::new();
    for (name, row) in rows {
        if catch_unwind(row).is_err() { failed.push(name); } else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}

#[test]
fn bounded_output_cases() {
    let rows: [(&str, fn()); 2] = [
        ("overrun", || {
            let payload = catch_unwind(|| bounded_output(
                &mut test_child("signed_commits::never_finishes").unwrap(),
                Duration::from_secs(5), "never_finishes did not finish")).unwrap_err();
            let message = *payload.downcast::<String>().unwrap();
            assert!(message.contains("never_finishes did not finish within 5000ms"), "{message}");
            assert!(message.contains("worker parked"), "{message}");
            assert!(message.contains("\nkill: ok\n"), "{message}");
            assert!(message.contains("\nexited before kill: no\n"), "{message}");
            assert!(message.contains("\nstdout eof: yes\n"), "{message}");
            assert!(message.contains("\nstderr eof: yes\n"), "{message}");
            assert!(message.contains("\nreaped: "), "{message}");
            assert!(!message.contains("\nreaped: not exited"), "{message}");
            assert!(!message.contains("\nreaped: try_wait failed"), "{message}");
            let reaped = message.split("\nreaped: ").nth(1).unwrap_or_default();
            assert!(["signal: ", "exit status: ", "exit code: "].iter().any(|form| reaped.starts_with(form)), "{message}");
        }),
        ("held pipe", || {
            let error = bounded_output(
                &mut test_child("signed_commits::spawns_holder").unwrap(),
                Duration::from_secs(20), "spawns_holder did not finish").unwrap_err();
            assert_eq!(error.kind(), ErrorKind::Other);
            let message = error.to_string();
            assert!(message.contains("pipe stayed open"), "{message}");
            assert!(message.contains("holder spawned"), "{message}");
        }),
    ];
    let mut failed = Vec::new();
    for (name, row) in rows {
        if catch_unwind(row).is_err() { failed.push(name); } else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}

#[test]
#[ignore = "subprocess worker"]
fn never_finishes() {
    println!("worker parked");
    loop {
        thread::park();
    }
}

#[test]
#[ignore = "subprocess worker"]
fn holds_pipe() { thread::sleep(Duration::from_secs(3)); }

#[test]
#[ignore = "subprocess worker"]
fn spawns_holder() {
    println!("holder spawned");
    drop(test_child("signed_commits::holds_pipe").unwrap().spawn().unwrap());
}

#[test]
#[ignore = "subprocess worker"]
fn worker() {
    let name = std::env::var("SIGNING_CASE").unwrap();
    let form = std::env::var("SIGNING_FORM").unwrap();
    let r = repo();
    let contents = tree(&r.git, &[("file", b"contents\n")]);
    let parent = commit(&r.git, &contents, &[], "parent\n");
    set_ref(&r.git, "refs/heads/main", &parent);
    raw_git(&r.git.repo(), &["symbolic-ref", "HEAD", "refs/heads/main"], &raw_opts());

    let key = r.path.join("key");
    let generated = bounded_output(Command::new("ssh-keygen")
        .args(["-t", "ed25519", "-N", "", "-f"]).arg(&key).arg("-q"), BOUND, "ssh-keygen did not generate a key").unwrap();
    assert!(generated.status.success(), "{}", String::from_utf8_lossy(&generated.stderr));
    let allowed = r.path.join("allowed_signers");
    let public_key = fs::read_to_string(key.with_extension("pub")).unwrap();
    fs::write(&allowed, format!("test@example.invalid {public_key}")).unwrap();
    raw_git(&r.git.repo(), &["config", "gpg.format", "ssh"], &raw_opts());
    for (setting, value) in [
        ("user.signingKey", if name == "missing-key" { r.path.join("absent") } else { key }),
        ("gpg.ssh.allowedSignersFile", allowed),
    ] {
        raw_git(&r.git.repo(), &["config", setting, value.to_str().unwrap()], &raw_opts());
    }
    if name != "unset" {
        raw_git(&r.git.repo(), &["config", "commit.gpgSign", "true"], &raw_opts());
    }
    let head = raw_git(&r.git.repo(), &["rev-parse", "HEAD"], &raw_opts()).stdout;
    let refs = raw_git(&r.git.repo(), &["for-each-ref"], &raw_opts()).stdout;
    let reachable = raw_git(&r.git.repo(), &["rev-list", "--all"], &raw_opts()).stdout;
    let answer = if form == "tree" {
        r.git.commit_tree(&contents, std::slice::from_ref(&parent), "signed test\n", None, None)
    } else {
        r.git.commit_with_hooks(&contents, std::slice::from_ref(&parent), "signed test\n", None, None)
            .map(|outcome| match outcome {
                HookedCommitOutcome::Committed { commit, .. } => commit,
                other => panic!("expected a commit, got {other:?}"),
            })
    };
    if name == "missing-key" {
        let error = answer.unwrap_err();
        let _: SigningFailed = error.signing_failed().expect("expected signing failure");
        assert!(error.args.is_empty(), "{:?}", error.args);
        assert_eq!(error.code, None);
        assert_eq!(raw_git(&r.git.repo(), &["rev-parse", "HEAD"], &raw_opts()).stdout, head);
        assert_eq!(raw_git(&r.git.repo(), &["for-each-ref"], &raw_opts()).stdout, refs);
        assert_eq!(raw_git(&r.git.repo(), &["rev-list", "--all"], &raw_opts()).stdout, reachable);
        return;
    }
    let id = answer.unwrap();
    if name == "signed" {
        raw_git(&r.git.repo(), &["verify-commit", id.as_str()], &raw_opts());
    } else {
        let commit = raw_git(&r.git.repo(), &["cat-file", "commit", id.as_str()], &raw_opts());
        assert!(!String::from_utf8(commit.stdout).unwrap().lines().any(|line| line.starts_with("gpgsig ")));
    }
}
