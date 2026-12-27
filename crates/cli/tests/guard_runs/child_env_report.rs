// codechi:test rit
use std::{ffi::OsStr, path::Path, process::Command};

pub fn child_env_report(cmd: &Command) -> String {
    let mut report = String::from("child env: ");
    let mut exists = "no";
    for key in ["TMP", "TEMP", "TMPDIR", "HOME", "USERPROFILE", "WINDIR", "SystemRoot", "COMSPEC", "USERNAME", "PATH"] {
        let mut value = None;
        for (name, entry) in cmd.get_envs() {
            if name.eq_ignore_ascii_case(OsStr::new(key)) {
                value = entry;
            }
        }
        if key == "TEMP" && value.is_some_and(|path| Path::new(path).is_dir()) {
            exists = "yes";
        }
        let text = value.unwrap_or_else(|| OsStr::new("unset")).to_string_lossy();
        report.push_str(&format!("{key}={text}; "));
    }
    format!("{report}TEMP folder exists after the child: {exists}")
}

#[cfg(test)]
mod tests {
    use crate::support::OwnDir;
    use std::process::Command;

    #[test]
    fn child_env_report() {
        let tmp = OwnDir::new();
        for (temp, expected) in [
            (Some(tmp.0.clone()), "TEMP folder exists after the child: yes"),
            (Some(tmp.0.join("missing")), "TEMP folder exists after the child: no"),
            (None, "TEMP folder exists after the child: no"),
        ] {
            let mut cmd = Command::new("git");
            cmd.env_clear().env("TMP", "/x/tmp").env("systemroot", "/x/root");
            if let Some(path) = &temp {
                cmd.env("TEMP", path);
            }
            let report = super::child_env_report(&cmd);
            assert!(report.starts_with("child env: TMP=/x/tmp; TEMP="), "{report}");
            if let Some(path) = &temp {
                assert!(report.contains(&format!("; TEMP={}; ", path.to_string_lossy())), "{report}");
            } else {
                assert!(report.contains("; TEMP=unset;"), "{report}");
            }
            assert!(report.contains(concat!(
                "; TMPDIR=unset; HOME=unset; USERPROFILE=unset; WINDIR=unset; ",
                "SystemRoot=/x/root; COMSPEC=unset; USERNAME=unset; PATH=unset; "
            )), "{report}");
            assert!(report.ends_with(expected), "{temp:?}: {report}");
        }

        let mut cmd = Command::new("git");
        cmd.env_clear().env("TEMP", &tmp.0).envs([
            ("TMP", "/a/tmp"), ("TMPDIR", "/a/tmpdir"), ("HOME", "/a/home"),
            ("USERPROFILE", "/a/profile"), ("WINDIR", "/a/windir"), ("SystemRoot", "/a/root"),
            ("comspec", "/a/cmd.exe"), ("USERNAME", "user"), ("Path", "/a/bin"),
        ]);
        assert_eq!(super::child_env_report(&cmd), format!(
            "child env: TMP=/a/tmp; TEMP={}; TMPDIR=/a/tmpdir; HOME=/a/home; USERPROFILE=/a/profile; \
             WINDIR=/a/windir; SystemRoot=/a/root; COMSPEC=/a/cmd.exe; USERNAME=user; PATH=/a/bin; \
             TEMP folder exists after the child: yes",
            tmp.0.to_string_lossy()
        ));
    }
}
