use std::path::PathBuf;

use super::{
    folder_positional, parse_new_args, parse_refresh_args, parse_request_args, parse_widen_args, parse_zone_args,
    FolderCommand,
};
use crate::args::{folder_sub_verb, FolderSub};

pub fn parse_folder_args(rest: &[String]) -> Result<FolderCommand, String> {
    let sub = folder_sub_verb(rest)?;
    let words = &rest[1..];
    match sub {
        FolderSub::New => parse_new_args(words),
        FolderSub::Zone | FolderSub::Restart => parse_zone_args(words, sub == FolderSub::Restart),
        FolderSub::Request => parse_request_args(words),
        FolderSub::Remove => {
            let (forces, words): (Vec<String>, Vec<String>) = words.iter().cloned().partition(|word| word == "--force");
            if forces.len() > 1 {
                return Err("--force is given twice".to_string());
            }
            let (drops, words): (Vec<String>, Vec<String>) = words.into_iter().partition(|word| word == "--drop");
            if drops.len() > 1 {
                return Err("--drop is given twice".to_string());
            }
            if !forces.is_empty() && !drops.is_empty() {
                return Err("--force and --drop cannot be given together".to_string());
            }
            let [path] = folder_positional("remove", ["<path>"], &words)?;
            Ok(FolderCommand::Remove { path: PathBuf::from(path), drop: !drops.is_empty(), force: !forces.is_empty() })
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
