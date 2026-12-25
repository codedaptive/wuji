// codechi:test rit
use crate::{json, support::{raw, signing_config, Fixture, REQUEST, SNAP}};
use wuji_api::GitRefs;

#[test]
fn save_signing_failure() {
    let mut failed = Vec::new();
    let key = "make the signing key available to git without a prompt (unlock it in gpg-agent or ssh-agent), then";
    for (name, args, repeat) in [
        ("json", &["--json", "save", "Save signing work"][..], "ccwuji --json save Save signing work"),
        ("plain", &["save", "Save signing work"][..], "ccwuji save 'Save signing work'"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let f = Fixture::new();
            f.write("src/file", b"signing work\n");
            signing_config(&f.request, &f.tmp.0);
            let branch = raw(&f.local(), &["rev-parse", REQUEST]);
            let head = raw(&f.local(), &["rev-parse", "HEAD"]);
            let snap = f.git.read_ref(SNAP).unwrap();
            let output = f.command(&f.request, args).env("GNUPGHOME", &f.tmp.0).output().unwrap();
            assert_eq!(f.git.read_ref(SNAP).unwrap(), snap, "{name}: snapshot ref moved");
            assert_eq!(raw(&f.local(), &["rev-parse", REQUEST]), branch, "{name}: request branch moved");
            assert_eq!(raw(&f.local(), &["rev-parse", "HEAD"]), head, "{name}: HEAD moved");
            assert_eq!(output.status.code(), Some(5), "{name}: {output:?}");
            let next = format!("{key} {repeat}");
            let lines = if name == "json" {
                let report = json::check(output, "save", 5, "signing-failed");
                assert_eq!(report.text("owner"), "whoever holds the signing key");
                assert_eq!(report.text("next"), next);
                assert!(report.text("output").contains("fake signer: no secret key\nfake signer: second line"));
                report.strings("lines").to_vec()
            } else {
                let text = String::from_utf8(output.stdout).unwrap();
                assert!(text.lines().any(|line| line == "owner: whoever holds the signing key"), "{text}");
                assert!(text.lines().any(|line| line == format!("next: {next}")), "{text}");
                text.lines().map(str::to_string).collect()
            };
            let first = lines.iter().position(|line| line == "the commit could not be signed: commit.gpgSign is on in this repository's git config").expect("missing signing failure line");
            let one = lines.iter().position(|line| line == "output: fake signer: no secret key").expect("missing signer first line");
            let two = lines.iter().position(|line| line == "output: fake signer: second line").expect("missing signer second line");
            assert!(first < one && one < two, "{lines:?}");
        });
        if result.is_err() { failed.push(name); } else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
