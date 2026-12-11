use crate::support::{script, Fixture, OwnDir};
use std::{fs, io::{BufRead, BufReader, Write}, path::Path, process::{Command, Output}};
use testkit::path_with_first;

pub struct Moot { pub dir: OwnDir }
impl Moot {
    pub fn new(behavior: &str) -> Self {
        let dir = OwnDir::new();
        script(&dir.0.join("mootx01"), br##"#!/bin/sh
printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$1" "$2" "$3" "$4" "$5" "$6" "$7" >> "$MOOT_LOG"
printf '%s\n' "$5" > "$MOOT_READY"
printf 'fake stdout\n'
printf 'fake stderr\n' >&2
if [ "$MOOT_BEHAVIOR" = block ]; then
  IFS= read -r release < "$MOOT_RELEASE"
  printf 'released\n' > "$MOOT_READY"
fi
[ "$MOOT_BEHAVIOR" != fail ]
"##);
        for name in ["ready", "release"] {
            assert!(Command::new("/usr/bin/mkfifo").arg(dir.0.join(name)).status().unwrap().success());
        }
        fs::write(dir.0.join("behavior"), behavior).unwrap();
        Self { dir }
    }
    pub fn command(&self, f: &Fixture, cwd: &Path, args: &[&str], mode: &str, session: &str) -> Command {
        let mut c = f.command(cwd, args);
        c.env("PATH", path_with_first(&self.dir.0)).env("CCWUJI_MOOT", mode)
            .env("CODETEAM_SESSION", session).env("MOOT_LOG", self.dir.0.join("log"))
            .env("MOOT_READY", self.dir.0.join("ready")).env("MOOT_RELEASE", self.dir.0.join("release"))
            .env("MOOT_BEHAVIOR", fs::read_to_string(self.dir.0.join("behavior")).unwrap());
        c
    }
    pub fn run(&self, f: &Fixture, cwd: &Path, args: &[&str], mode: &str, session: &str) -> Output {
        self.command(f, cwd, args, mode, session).output().unwrap()
    }
    pub fn handshake(&self, session: &str) {
        loop {
            let file = fs::File::open(self.dir.0.join("ready")).unwrap();
            for line in BufReader::new(file).lines() {
                if line.unwrap().contains(&format!("\"session\":\"{session}\"")) { return; }
            }
        }
    }
    pub fn records(&self, session: &str) -> Vec<String> {
        self.handshake(session);
        fs::read_to_string(self.dir.0.join("log")).unwrap().lines().map(str::to_owned).collect()
    }
    pub fn one(&self, session: &str, kind: &str, verb: &str, exit: i32) -> String {
        let records = self.records(session);
        assert_eq!(records.len(), 1, "{records:?}");
        let parts: Vec<_> = records[0].split('\t').collect();
        assert_eq!(parts.len(), 7, "{records:?}");
        assert_eq!(&parts[..4], &["query", "write_journal", "--", "--content"]);
        assert_eq!(parts[5], "--tags");
        assert_eq!(parts[6], format!("ccwuji,ccwuji-{kind}"));
        for field in [format!("\"kinds\":[\"{kind}\"]"), format!("\"verb\":\"{verb}\""), format!("\"exit\":{exit}"), format!("\"session\":\"{session}\"")] {
            assert!(parts[4].contains(&field), "missing {field}: {}", parts[4]);
        }
        let mut rest = parts[4];
        for key in ["ccwuji", "time", "kinds", "verb", "outcome", "exit", "repo", "folder", "zone", "request", "actor", "why", "owner", "next", "paths", "paths_more", "ops", "session"] {
            let marker = format!("\"{key}\":");
            let at = rest.find(&marker).unwrap_or_else(|| panic!("missing or out-of-order {key}: {}", parts[4]));
            rest = &rest[at + marker.len()..];
        }
        parts[4].to_owned()
    }
    pub fn release(&self) {
        writeln!(fs::OpenOptions::new().write(true).open(self.dir.0.join("release")).unwrap(), "release").unwrap();
        let mut line = String::new();
        BufReader::new(fs::File::open(self.dir.0.join("ready")).unwrap()).read_line(&mut line).unwrap();
        assert_eq!(line, "released\n");
    }
}

pub fn config(f: &Fixture, flag: &str) {
    let out = crate::init::init(f, &["--replace", flag]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
}
