use std::collections::BTreeMap;
use std::path::PathBuf;

use gitio::Git;
use wuji_api::{GitFolder, GitHistory, GitRefs, GitRepo};
use wuji_system::System;
use wuji_types::{FolderKind, FolderLeft, FolderRecord, ListedRecord, Oid, Presence, Worktree};

use super::{
    failed, held_elsewhere, keeper_tips, read_unfinished, request_joined, BranchFact, Unfinished, UninitFacts,
    UnsavedFolder,
};
use verbs::config::{snapshot_settings_for, Config, SnapshotSettings};
use crate::folder::{listed_snapshot_target, remove_saved_state};
use crate::read_listed_record;
use verbs::report::Report;

type Requests = BTreeMap<String, (PathBuf, Option<Oid>)>;

pub fn read_uninit_facts(git: &Git, config: &Config, actor: &str) -> Result<UninitFacts, Report> {
    let mut facts = UninitFacts::default();
    let refs = git.list_refs("refs/").map_err(failed)?;
    let keepers = keeper_tips(git, &refs, config.origin_branch.as_deref()).map_err(failed)?;
    let requests = read_folders(git, config, actor, &mut facts)?;
    for left in folders::uninit_folder_checks(git, &System).map_err(failed)? {
        if let FolderLeft::GoneSnapshot { snapshot, .. } = &left {
            if held_elsewhere(git, snapshot, &keepers).map_err(failed)? {
                continue;
            }
        }
        facts.folders_left.push(left);
    }
    let tips: BTreeMap<_, _> = refs.iter().map(|(oid, name)| (name.as_str(), oid)).collect();
    for (tip, full) in &refs {
        let name = full.strip_prefix("refs/heads/").unwrap_or(full);
        let (list, kept, folder) = match name.split('/').collect::<Vec<_>>().as_slice() {
            ["req", zone, _] => {
                let request = requests.get(name);
                let base = request.and_then(|(_, base)| base.as_ref());
                let zone = tips.get(format!("refs/heads/zone/{zone}").as_str()).copied();
                let joined = request_joined(git, config, tip, zone, base).map_err(failed)?;
                (&mut facts.requests, joined, request.map(|(path, _)| path.clone()))
            }
            ["try", zone, request, _] => {
                let branch = format!("req/{zone}/{request}");
                let kept = match tips.get(format!("refs/heads/{branch}").as_str()) {
                    Some(parent) => git.is_ancestor(tip, parent).map_err(failed)?,
                    None => false,
                };
                (&mut facts.attempts, kept, requests.get(&branch).map(|(path, _)| path.clone()))
            }
            ["zone", _] => (&mut facts.zones, false, None),
            _ if full.starts_with("refs/wuji/dropped/") => (&mut facts.dropped, false, None),
            _ if full.starts_with("refs/wuji/kept/") => (&mut facts.kept_checkouts, false, None),
            _ => continue,
        };
        let held = held_elsewhere(git, tip, &keepers).map_err(failed)?;
        list.push(BranchFact { name: name.into(), kept, held, folder });
    }
    Ok(facts)
}

fn read_folders(git: &Git, config: &Config, actor: &str, facts: &mut UninitFacts) -> Result<Requests, Report> {
    let common = git.common_dir().map_err(failed)?;
    let landing = common.join("wuji/landing.json");
    if landing.try_exists().map_err(failed)? {
        facts.unfinished.push(Unfinished {
            line: format!("a landing is in flight ({})", landing.display()),
            next: "ccwuji publish or ccwuji back-out".into(),
        });
    }
    let mut requests = Requests::new();
    let settings = snapshot_settings_for(config);
    for entry in git.worktree_list().map_err(failed)?.iter().filter(|entry| !entry.bare) {
        let record = match entry.admin_dir.as_deref() {
            Some(dir) => read_listed_record(dir).map_err(failed)?,
            None => None,
        };
        let branch = entry.branch.as_deref().unwrap_or_default();
        let zone = match &record {
            Some(ListedRecord::Folder(record)) => record.zone.as_str(),
            Some(ListedRecord::Checkout(_)) | None => branch.trim_start_matches("refs/heads/zone/"),
        };
        let dir = entry.admin_dir.as_deref().unwrap_or(&common);
        facts.unfinished.extend(read_unfinished(dir, &entry.path, zone)?);
        if let Some(req) = branch.strip_prefix("refs/heads/req/") {
            requests.entry(format!("req/{req}")).or_insert_with(|| (entry.path.clone(), None));
        }
        let Some(record) = &record else { continue };
        if let ListedRecord::Folder(FolderRecord { kind: FolderKind::Request, request: Some(req), base, .. }) = record {
            requests.insert(format!("req/{zone}/{req}"), (entry.path.clone(), Some(base.clone())));
        }
        if unsaved(git, entry, record, &settings, actor)? {
            facts.unsaved.push(UnsavedFolder { path: entry.path.clone(), zone: is_zone_folder(record) });
        }
    }
    Ok(requests)
}

fn is_zone_folder(record: &ListedRecord) -> bool {
    matches!(record, ListedRecord::Folder(FolderRecord { kind: FolderKind::Zone, .. }))
}

fn unsaved(
    git: &Git,
    entry: &Worktree,
    record: &ListedRecord,
    settings: &SnapshotSettings,
    actor: &str,
) -> Result<bool, Report> {
    if folders::folder_presence(&System, entry).map_err(failed)? != Presence::Present {
        return Ok(false);
    }
    if is_zone_folder(record) {
        let paths = git.status_paths(&entry.path).map_err(failed)?;
        return Ok(!paths.changed.is_empty() || !paths.untracked.is_empty() || !paths.conflicted.is_empty());
    }
    let target = listed_snapshot_target(record, actor).ok_or_else(|| failed("folder record names no request"))?;
    let (saved, refused) = remove_saved_state(git, &entry.path, Some(&target), true, settings, None)
        .map_err(|report| Report { verb: "uninit".into(), ..report })?;
    Ok(!saved || !refused.is_empty())
}
