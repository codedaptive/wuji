//! The words of `ccwuji folder request`, read into a FolderCommand::Request.

use std::path::PathBuf;

use super::{folder_positional, FolderCommand};
use crate::args::{check_partner_names, cut_partners};

/// `folder request <zone> <request> <path> --paths <path>... [--with <zone>|<zone>/<request>|<zone>@<commit>]...`. `--paths` is
/// required, once, after the three positional words, and takes the words after it up to the next --with (at least
/// one; an empty or dashed one is refused). `--with <value>` or `--with=<value>`, the request's partner, is
/// repeatable anywhere after those three words, kept in order and read by cut_partners; check_partner_names then
/// refuses the request's own zone (or a request of it) and a zone named twice. A word between the three positional
/// ones and --paths that is no --with goes to folder_positional, which refuses it.
pub(crate) fn parse_request_args(words: &[String]) -> Result<FolderCommand, String> {
    let Some(at) = words.iter().position(|word| word == "--paths") else {
        return Err("folder request needs --paths <path>...".to_string());
    };
    let (head, tail) = (&words[..at], &words[at + 1..]);
    let mut named = head[..head.len().min(3)].to_vec();
    let (mut partners, others) = cut_partners(&head[named.len()..])?;
    named.extend(others);
    let [zone, request, path] = folder_positional("request", ["<zone>", "<request>", "<path>"], &named)?;
    let paths_end = tail.iter().position(|word| word == "--with" || word.starts_with("--with=")).unwrap_or(tail.len());
    let paths = &tail[..paths_end];
    if paths.is_empty() {
        return Err("--paths needs at least one path".to_string());
    }
    if tail.iter().any(|word| word == "--paths") {
        return Err("--paths is given twice".to_string());
    }
    if let Some(word) = paths.iter().find(|word| word.is_empty() || word.starts_with('-')) {
        return Err(format!("unknown folder request argument {word:?}"));
    }
    let (after, extra) = cut_partners(&tail[paths_end..])?;
    if let Some(extra) = extra.first() {
        return Err(format!("unexpected word {extra:?} in folder request"));
    }
    partners.extend(after);
    let names: Vec<_> = partners.iter().map(|p| p.name.clone()).collect();
    check_partner_names(zone, &names)?;
    let (zone, request, path, paths) = (zone.to_string(), request.to_string(), PathBuf::from(path), paths.to_vec());
    Ok(FolderCommand::Request { zone, request, path, paths, partners })
}
