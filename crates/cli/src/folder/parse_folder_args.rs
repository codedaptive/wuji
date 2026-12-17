//! The words of `ccwuji folder` after its globals, read into the sub-verb they ask for.

use std::path::PathBuf;

use super::{
    folder_positional, parse_refresh_args, parse_request_args, parse_widen_args, parse_zone_args, FolderCommand,
};
use crate::args::{folder_sub_verb, FolderSub};

/// The first word is the sub-verb (folder_sub_verb, whose Err is returned as it is). zone and restart are read by
/// parse_zone_args, request's by parse_request_args, refresh's by parse_refresh_args and widen's by
/// parse_widen_args; remove takes its <path> and `--drop` at most once, before or after it (twice is refused naming
/// it); remove's other words and release, narrow, attempts, keep and drop each take exactly their positional words
/// (folder_positional). n and k are whole numbers from 1 to u32::MAX written without sign or leading zero. The Err is
/// the reason and names the word refused.
pub fn parse_folder_args(rest: &[String]) -> Result<FolderCommand, String> {
    let sub = folder_sub_verb(rest)?;
    let words = &rest[1..];
    match sub {
        FolderSub::Zone | FolderSub::Restart => parse_zone_args(words, sub == FolderSub::Restart),
        FolderSub::Request => parse_request_args(words),
        FolderSub::Remove => {
            let (drops, words): (Vec<String>, Vec<String>) = words.iter().cloned().partition(|word| word == "--drop");
            if drops.len() > 1 {
                return Err("--drop is given twice".to_string());
            }
            let [path] = folder_positional("remove", ["<path>"], &words)?;
            Ok(FolderCommand::Remove { path: PathBuf::from(path), drop: !drops.is_empty() })
        }
        FolderSub::Refresh => parse_refresh_args(words),
        FolderSub::Release => {
            let [path] = folder_positional("release", ["<path>"], words)?;
            Ok(FolderCommand::Release { path: PathBuf::from(path) })
        }
        FolderSub::Widen => parse_widen_args(words),
        FolderSub::Narrow => {
            let [path] = folder_positional("narrow", ["<path>"], words)?;
            Ok(FolderCommand::Narrow { path: PathBuf::from(path) })
        }
        FolderSub::Attempts => {
            let [n, dir] = folder_positional("attempts", ["<n>", "<dir>"], words)?;
            Ok(FolderCommand::Attempts { n: count("<n>", n)?, dir: PathBuf::from(dir) })
        }
        FolderSub::Keep => {
            let [k] = folder_positional("keep", ["<k>"], words)?;
            Ok(FolderCommand::Keep { k: count("<k>", k)? })
        }
        FolderSub::Drop => {
            let [] = folder_positional("drop", [], words)?;
            Ok(FolderCommand::Drop)
        }
    }
}

/// A whole number from 1 to u32::MAX, digits only, no leading zero.
fn count(name: &str, word: &str) -> Result<u32, String> {
    let canonical = word.bytes().all(|byte| byte.is_ascii_digit()) && !word.starts_with('0');
    canonical
        .then(|| word.parse::<u32>().ok())
        .flatten()
        .ok_or_else(|| format!("{name} is a whole number from 1 to {}, not {word:?}", u32::MAX))
}
