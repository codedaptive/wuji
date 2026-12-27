// codechi:test zit
use wuji_api::{GitFolder, GitObjects, GitRepo};
use crate::fixture::{commit, repo, set_ref, tree};
use crate::support::raw_opts;
use std::{
    fs,
    io::{self, ErrorKind, Read},
    panic::catch_unwind,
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
            Err(error) => return error.to_string(),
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
            let kill = child.kill().map_or_else(|error| error.to_string(), |()| "ok".to_owned());
            let reaped = reaped_within_grace(&mut child);
            drained_within_grace([&stdout_reader, &stderr_reader]);
            panic!(
                "{overrun} within {}ms\nkill: {kill}\nreaped: {reaped}\nstdout: {}\nstderr: {}",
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

fn signing_cases(form: &str) {
    let environment = ["HOME", "USERPROFILE", "TMP", "TEMP", "PATH"].map(|name| format!("{name}={}",
        std::env::var_os(name).map_or_else(|| "<unset>".to_owned(), |value| value.to_string_lossy().into_owned())));
    let probe_overrun = format!("ssh-keygen did not answer ({})", environment.join(", "));
    match bounded_output(Command::new("ssh-keygen").arg("-?"), BOUND, &probe_overrun) {
        Err(error) if error.kind() == ErrorKind::NotFound =>
            panic!("ssh-keygen is not installed: signed_commits needs it"),
        Err(error) => panic!("ssh-keygen could not start: {error}"),
        Ok(_) => {}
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
}

#[test]
fn commit_tree_signing() { signing_cases("tree"); }

#[test]
fn commit_with_hooks_signing() { signing_cases("hooks"); }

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
            assert!(message.contains("\nreaped: "), "{message}");
            assert!(!message.contains("\nreaped: not exited"), "{message}");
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
