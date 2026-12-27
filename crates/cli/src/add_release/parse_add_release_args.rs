use land::{LineVersion, ReleaseAsk};

use super::AddReleaseWords;

pub(crate) fn parse_add_release_args(rest: &[String]) -> Result<AddReleaseWords, String> {
    let mut read = Read::default();
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        match word.as_str() {
            "--feature" => read.ask(word, ReleaseAsk::Feature)?,
            "--major" => read.ask(word, ReleaseAsk::Major)?,
            "--version" => {
                read.claim(word)?;
                let version = release_version(value(words.next(), "--version needs a version <X.Y>")?)?;
                read.ask(word, version)?;
            }
            "--from" => read.from(value(words.next(), "--from needs a revision: <rev> or <role>=<rev>")?)?,
            "--policy-at" => read.policy_at(words.next())?,
            "--dry-run" => read.dry_run = true,
            _ => return Err(format!("unexpected word {word:?}")),
        }
    }
    let Some((_, ask)) = read.asked else {
        return Err("add-release needs one of --feature, --major and --version".to_string());
    };
    Ok(AddReleaseWords {
        ask,
        from: read.from,
        role_froms: read.role_froms,
        policy_at: read.policy_at,
        dry_run: read.dry_run,
    })
}

#[derive(Default)]
struct Read<'a> {
    asked: Option<(&'a str, ReleaseAsk)>,
    from: Option<String>,
    role_froms: Vec<(String, String)>,
    policy_at: Option<String>,
    dry_run: bool,
}

impl<'a> Read<'a> {
    fn claim(&self, word: &str) -> Result<(), String> {
        match self.asked {
            None => Ok(()),
            Some((first, _)) if first == word => Err(format!("{word} is given twice")),
            Some((first, _)) => {
                Err(format!("{first} and {word} are both given; give one of --feature, --major and --version"))
            }
        }
    }

    fn ask(&mut self, word: &'a str, ask: ReleaseAsk) -> Result<(), String> {
        self.claim(word)?;
        self.asked = Some((word, ask));
        Ok(())
    }

    fn policy_at(&mut self, word: Option<&String>) -> Result<(), String> {
        if self.policy_at.is_some() {
            return Err("--policy-at is given twice".to_string());
        }
        self.policy_at = Some(value(word, "--policy-at needs a commit")?.to_string());
        Ok(())
    }

    fn from(&mut self, value: &str) -> Result<(), String> {
        match value.split_once('=') {
            None if self.from.is_some() => Err(format!("--from {value} is given after another --from <rev>")),
            None => {
                self.from = Some(value.to_string());
                Ok(())
            }
            Some((role, rev)) if role.is_empty() || rev.is_empty() => {
                Err(format!("--from {value} needs both a role and a revision: <role>=<rev>"))
            }
            Some((role, _)) if self.role_froms.iter().any(|(given, _)| given == role) => {
                Err(format!("--from {role}=<rev> is given twice for the role {role}"))
            }
            Some((role, rev)) => {
                self.role_froms.push((role.to_string(), rev.to_string()));
                Ok(())
            }
        }
    }
}

fn value<'a>(word: Option<&'a String>, missing: &str) -> Result<&'a str, String> {
    match word {
        Some(word) if !word.is_empty() && !word.starts_with("--") => Ok(word.as_str()),
        _ => Err(missing.to_string()),
    }
}

fn release_version(word: &str) -> Result<ReleaseAsk, String> {
    let bad = || format!("{word:?} is not a version <X.Y>: two whole numbers joined by a dot");
    let (major, minor) = word.split_once('.').ok_or_else(bad)?;
    Ok(ReleaseAsk::Version(LineVersion {
        major: number(major).ok_or_else(bad)?,
        minor: number(minor).ok_or_else(bad)?,
    }))
}

fn number(part: &str) -> Option<u64> {
    if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    part.parse().ok()
}
