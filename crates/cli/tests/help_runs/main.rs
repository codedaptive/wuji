// codechi:test zit
#[allow(dead_code)]
#[path = "../common/json.rs"]
mod json;

use std::ffi::OsString;
use std::path::PathBuf;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

struct EmptyDir(PathBuf);

impl EmptyDir {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "ccwuji-help-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for EmptyDir {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

fn run(args: &[OsString]) -> Output {
    let dir = EmptyDir::new();
    let output = Command::new(env!("CARGO_BIN_EXE_ccwuji"))
        .args(args)
        .current_dir(&dir.0)
        .env_clear()
        .env("HOME", &dir.0)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 0, "files created for {args:?}");
    output
}

fn words(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

#[cfg(unix)]
fn invalid() -> OsString {
    use std::os::unix::ffi::OsStrExt;
    std::ffi::OsStr::from_bytes(b"\xff\xfe").into()
}

#[cfg(windows)]
fn invalid() -> OsString {
    use std::os::windows::ffi::OsStringExt;
    OsString::from_wide(&[0xD800])
}

fn usage_prefix(form: &[&str]) -> String {
    format!("ccwuji {} ", form.join(" "))
}

fn plain_help(output: Output, form: &[&str]) {
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(0), "stdout: {stdout}\nstderr: {}", String::from_utf8_lossy(&output.stderr));
    assert!(stdout.lines().next().unwrap_or("").starts_with(&format!("ccwuji {} ", form[0])), "stdout: {stdout}");
    assert!(stdout.lines().any(|line| line.starts_with(&usage_prefix(form))), "stdout: {stdout}");
}

fn json_help(output: Output, form: &[&str]) {
    let report = json::check(output, "help", 0, "help");
    let entries = report.items("verbs");
    assert_eq!(entries.len(), if form[0] == "folder" { 3 } else { 1 }, "verbs: {entries:?}");
    let fields = entries.iter().find_map(|entry| {
        let json::Value::Object(fields) = entry else { return None };
        fields.iter().any(|(key, value)| matches!((key.as_str(), value), ("usage", json::Value::Texts(forms)) if forms.iter().any(|line| line.starts_with(&usage_prefix(form)))))
            .then_some(fields)
    }).expect("a row for this form");
    assert!(fields.iter().any(|(key, value)| key == "name" && value == &json::Value::Text(form[0].to_string())), "entry: {fields:?}");
    let usage = fields.iter().find_map(|(key, value)| match (key.as_str(), value) {
        ("usage", json::Value::Texts(forms)) => Some(forms),
        _ => None,
    });
    assert!(usage.is_some_and(|forms| forms.iter().any(|line| line.starts_with(&usage_prefix(form)))), "entry: {fields:?}");
}

enum Expect<'a> {
    Plain(&'a [&'a str]),
    Json(&'a [&'a str]),
    NotUtf8,
}

struct Row<'a> {
    name: String,
    args: Vec<OsString>,
    expect: Expect<'a>,
}

fn check_row(row: &Row) {
    let output = run(&row.args);
    match row.expect {
        Expect::Plain(form) => plain_help(output, form),
        Expect::Json(form) => json_help(output, form),
        Expect::NotUtf8 => {
            let report = json::check(output, "", 2, "usage");
            assert!(report.lines().contains("is not UTF-8"));
        }
    }
}

fn run_rows(rows: &[Row]) -> Vec<String> {
    let next = AtomicUsize::new(0);
    let failures = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |workers| workers.get()) {
            scope.spawn(|| {
                while let Some(row) = rows.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if let Err(error) = std::panic::catch_unwind(|| check_row(row)) {
                        let reason = error.downcast_ref::<String>().map(String::as_str)
                            .or_else(|| error.downcast_ref::<&str>().copied()).unwrap_or("unknown panic");
                        failures.lock().unwrap().push(format!("{}: {reason}", row.name));
                    }
                }
            });
        }
    });
    let mut failures = failures.into_inner().unwrap();
    failures.sort();
    failures
}

#[test]
fn help_precedes_every_other_check() {
    let report = json::check(run(&words(&["--json", "nosuch"])), "nosuch", 2, "usage");
    let verbs = report.strings("lines").iter().find_map(|line| line.strip_prefix("verbs: ")).unwrap();
    let mut forms: Vec<Vec<&str>> = verbs.split(", ").map(|verb| vec![verb]).collect();
    forms.extend([
        vec!["folder", "zone"], vec!["folder", "restart"], vec!["folder", "request"], vec!["folder", "remove"],
        vec!["folder", "attempts"], vec!["folder", "keep"], vec!["folder", "drop"],
        vec!["folder", "refresh"], vec!["folder", "release"], vec!["folder", "widen"],
        vec!["folder", "narrow"], vec!["guard", "install"], vec!["guard", "status"],
        vec!["evidence", "add"], vec!["evidence", "list"],
    ]);
    let mut rows = Vec::new();
    for form in &forms {
        for flag in ["--help", "-h"] {
            for extra in [&[][..], &["--actor", "someone"], &["--key", "k1"], &["--actor=someone"], &["--json"]] {
                let mut args = words(form);
                args.extend(words(extra));
                args.push(flag.into());
                rows.push(Row {
                    name: format!("{} {} {flag}", form.join(" "), extra.join(" ")),
                    args,
                    expect: if extra.contains(&"--json") { Expect::Json(form) } else { Expect::Plain(form) },
                });
            }
        }
    }
    let invalid = invalid();
    for (name, args, expect) in [
        ("disk <non-UTF-8> --help", vec![OsString::from("disk"), invalid.clone(), "--help".into()], Expect::Plain(&["disk"])),
        ("save -h <non-UTF-8>", vec![OsString::from("save"), "-h".into(), invalid.clone()], Expect::Plain(&["save"])),
        ("disk <non-UTF-8> without help", vec![OsString::from("--json"), "disk".into(), invalid.clone()], Expect::NotUtf8),
        ("help <non-UTF-8>", vec![OsString::from("--json"), "help".into(), invalid.clone()], Expect::NotUtf8),
        ("--actor <non-UTF-8> help", vec![OsString::from("--json"), "--actor".into(), invalid.clone(), "help".into()], Expect::NotUtf8),
    ] {
        rows.push(Row { name: name.to_string(), args, expect });
    }
    let failures = run_rows(&rows);
    let count = rows.len();
    assert!(failures.is_empty(), "{} of {count} rows failed:\n{}", failures.len(), failures.join("\n"));
}
