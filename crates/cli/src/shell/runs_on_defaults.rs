use std::path::Path;

use verbs::context::{ContextError, FolderContext};
use wuji_types::ListedRecord;

use crate::args::ParsedArgs;
use crate::folder::{parse_folder_args, FolderCommand};

const CHECKOUT_VERBS: &[&str] =
    &["status", "save", "snapshot", "save-push", "absorb", "need", "join", "resolve", "undo"];

pub(crate) fn runs_on_defaults(
    args: &ParsedArgs,
    folder: Option<&FolderContext>,
    cwd: &Path,
    read_folder: &dyn Fn(&Path) -> Result<FolderContext, ContextError>,
) -> bool {
    if args.verb.name == "push" {
        return true;
    }
    let is_checkout = |folder: &FolderContext| matches!(folder.record, ListedRecord::Checkout(_));
    let checkout_at = |path: &Path| read_folder(path).as_ref().is_ok_and(is_checkout);
    if args.verb.name == "folder" {
        return match parse_folder_args(&args.rest) {
            Ok(FolderCommand::New { .. }) => true,
            Ok(FolderCommand::Remove { path, .. } | FolderCommand::Widen { path, .. } | FolderCommand::Narrow { path }) => {
                checkout_at(&cwd.join(&path))
            }
            _ => false,
        };
    }
    CHECKOUT_VERBS.contains(&args.verb.name) && folder.map_or_else(|| checkout_at(cwd), is_checkout)
}
