use std::collections::BTreeMap;
use std::path::PathBuf;

use gitio::Git;
use wuji_api::{GitFolder, GitHistory, GitRefs, GitRepo};
use wuji_system::System;
use wuji_types::{FolderKind, FolderLeft, FolderRecord, Oid, Presence, Worktree};

use super::{
    failed, held_elsewhere, keeper_tips, read_unfinished, request_joined, BranchFact, Unfinished, UninitFacts,
    UnsavedFolder,
};
use verbs::config::{snapshot_settings_for, Config, SnapshotSettings};
use crate::folder::remove_saved_state;
use verbs::report::Report;
use crate::save::snapshot_target_for;

type Requests = BTreeMap<String, (PathBuf, Option<Oid>)>;

pub fn read_uninit_facts(git: &Git, config: &Config, actor: &str) -> Result<UninitFacts, Report> {
    let mut facts = UninitFacts::default();
    let refs = git.list_refs("refs/").map_err(failed)?;
    let keepers = keeper_tips(git, &refs, &config.origin_branch).map_err(failed)?;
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
            Some(dir) => folders::make::read_folder_record(&System, dir).map_err(failed)?,
            None => None,
        };
        let branch = entry.branch.as_deref().unwrap_or_default();
        let zone = record.as_ref().map(|r| r.zone.as_str()).unwrap_or_else(|| branch.trim_start_matches("refs/heads/zone/"));
        let dir = entry.admin_dir.as_deref().unwrap_or(&common);
        facts.unfinished.extend(read_unfinished(dir, &entry.path, zone)?);
        if let Some(req) = branch.strip_prefix("refs/heads/req/") {
            requests.entry(format!("req/{req}")).or_insert_with(|| (entry.path.clone(), None));
        }
        let Some(record) = &record else { continue };
        if let (FolderKind::Request, Some(req)) = (record.kind, &record.request) {
            requests.insert(format!("req/{zone}/{req}"), (entry.path.clone(), Some(record.base.clone())));
        }
        if unsaved(git, entry, record, &settings, actor)? {
            facts.unsaved.push(UnsavedFolder { path: entry.path.clone(), kind: record.kind });
        }
    }
    Ok(requests)
}

fn unsaved(
    git: &Git,
    entry: &Worktree,
    record: &FolderRecord,
    settings: &SnapshotSettings,
    actor: &str,
) -> Result<bool, Report> {
    if folders::folder_presence(git, &System, entry).map_err(failed)? != Presence::Present {
        return Ok(false);
    }
    if record.kind == FolderKind::Zone {
        let paths = git.status_paths(&entry.path).map_err(failed)?;
        return Ok(!paths.changed.is_empty() || !paths.untracked.is_empty() || !paths.conflicted.is_empty());
    }
    let target = snapshot_target_for(record, actor).ok_or_else(|| failed("folder record names no request"))?;
    let (saved, refused) = remove_saved_state(git, &entry.path, Some(&target), record.kind, true, settings)
        .map_err(|report| Report { verb: "uninit".into(), ..report })?;
    Ok(!saved || !refused.is_empty())
}
