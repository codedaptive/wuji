//! The words of `ccwuji stats`: the optional `--zone <zone>` and `--since <when>`. Tested by stats_args_tests.

/// `rest` may hold `--zone <z>` and `--since <when>`, each once, each also as `--x=<v>`; a flag not given is None
/// (every zone; the default period). The --since word is returned as given, for since_cutoff to read. A missing,
/// empty or dashed value, a flag given twice, or any other word is Err with the reason, which the caller reports as
/// stats' usage (exit 2).
pub fn stats_args(rest: &[String]) -> Result<(Option<String>, Option<String>), String> {
    let (mut zone, mut since) = (None, None);
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        let (flag, inline) = match word.split_once('=') {
            Some((flag, value)) => (flag, Some(value)),
            None => (word.as_str(), None),
        };
        let (slot, what) = match flag {
            "--zone" => (&mut zone, "a zone name"),
            "--since" => (&mut since, "a period"),
            _ => return Err(format!("unknown word {word:?}")),
        };
        let value = match inline {
            Some(value) => value,
            None => words.next().map(String::as_str).ok_or_else(|| format!("{flag} needs a value"))?,
        };
        if value.is_empty() || value.starts_with('-') {
            return Err(format!("{flag} needs {what}, not {value:?}"));
        }
        if slot.is_some() {
            return Err(format!("{flag} is given twice"));
        }
        *slot = Some(value.to_string());
    }
    Ok((zone, since))
}
