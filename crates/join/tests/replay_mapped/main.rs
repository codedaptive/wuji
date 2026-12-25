// codechi:test zit
mod continued;
mod support;

use std::path::PathBuf;
use support::*;
use wuji_api::{FileSystem, GitHistory, GitObjects, GitRepo};
use wuji_types::{GitError, JoinError, MergeTreeOutcome, Oid, ReplayResult};

#[test]
fn bridge_mapping_keeps_the_partner_as_a_parent() {
    let f = Fixture::new();
    let who = author("Author", "1700000000 +0000");
    let partner = f.commit(&[], &[], "partner\n", &who);
    let base = f.commit(&[], &[&partner], "base\n", &who);
    let onto = f.commit(&[("z", b"keep")], &[&base], "onto\n", &who);
    let first = f.commit(&[("x", b"new")], &[&base], "first\n", &who);
    let bridge = f.commit(&[("x", b"new")], &[&first, &partner], "bridge\n", &who);
    f.anchor(&onto, &bridge);
    let out = mapped(&f, &base, &onto).unwrap();
    let tip = clean(&out.result);
    let entries = pairs(&out);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].0, first);
    assert_eq!(entries[1], (bridge, tip.clone()));
    let info = f.git.commit_info(&tip).unwrap();
    assert_eq!(info.parents, vec![entries[0].1.clone(), partner]);
    assert_eq!(info.tree, f.tree(&[("x", b"new"), ("z", b"keep")]));
    assert_eq!(f.git.commit_info(&entries[0].1).unwrap().parents, vec![onto]);
}

#[test]
fn bridge_partner_inside_range_is_not_mapped_or_replayed() {
    let f = Fixture::new();
    let who = author("Author", "1700000000 +0000");
    let base = f.commit(&[], &[], "base\n", &who);
    let partner = f.commit(&[("p", b"1")], &[&base], "partner\n", &who);
    let onto = f.commit(&[("z", b"keep")], &[&base], "onto\n", &who);
    let first = f.commit(&[("x", b"new")], &[&base], "first\n", &who);
    let bridge = f.commit(&[("x", b"new")], &[&first, &partner], "bridge\n", &who);
    f.anchor(&onto, &bridge);
    let out = mapped(&f, &base, &onto).unwrap();
    let tip = clean(&out.result);
    let entries = pairs(&out);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].0, first);
    assert_eq!(entries[1], (bridge, tip.clone()));
    assert!(entries.iter().all(|(_, replayed)| f.git.commit_info(replayed).unwrap().message != "partner\n"));
    let first_info = f.git.commit_info(&entries[0].1).unwrap();
    assert_eq!(first_info.parents, vec![onto]);
    assert_eq!(first_info.tree, f.tree(&[("x", b"new"), ("z", b"keep")]));
    let bridge_info = f.git.commit_info(&tip).unwrap();
    assert_eq!(bridge_info.parents, vec![entries[0].1.clone(), partner]);
    assert_eq!(bridge_info.tree, f.tree(&[("x", b"new"), ("z", b"keep")]));
}

#[test]
fn bridge_merges_in_ting_shape_replay_on_the_first_parent_line_and_skip_the_off_line_pause() {
    let f = Fixture::new();
    let who = author("Author", "1700000000 +0000");
    let base = f.commit(&[("a", b"base")], &[], "base\n", &who);
    let onto = f.commit(&[("a", b"base"), ("z", b"keep")], &[&base], "onto\n", &who);
    let c1 = f.commit(&[("a", b"base"), ("x", b"1")], &[&base], "c1\n", &who);
    let p1 = f.commit(&[("a", b"base"), ("p", b"1")], &[&base], "partner one\n", &who);
    let b1 = f.commit(&[("a", b"base"), ("x", b"1")], &[&c1, &p1], "bridge one\n", &who);
    let pause = f.commit(&[("a", b"base"), ("z", b"other")], &[&base], "pause partner\n", &who);
    let p2 = f.commit(&[("a", b"base"), ("z", b"other"), ("r", b"2")], &[&pause], "partner two\n", &who);
    let c2 = f.commit(&[("a", b"base"), ("x", b"1"), ("y", b"2")], &[&b1], "c2\n", &who);
    let b2 = f.commit(&[("a", b"base"), ("x", b"1"), ("y", b"2")], &[&c2, &p2], "bridge two\n", &who);
    let c3 = f.commit(&[("a", b"base"), ("x", b"1"), ("y", b"2"), ("w", b"3")], &[&b2], "c3\n", &who);
    f.anchor(&onto, &c3);
    let out = mapped(&f, &base, &onto).unwrap();
    let tip = clean(&out.result);
    let entries = pairs(&out);
    assert_eq!(entries.iter().map(|(source, _)| source.clone()).collect::<Vec<_>>(), vec![c1, b1, c2, b2, c3.clone()]);
    assert_eq!(entries[4].1, tip);
    assert!(entries.iter().all(|(source, _)| ![&pause, &p1, &p2].contains(&source)));
    assert!(entries.iter().all(|(_, replayed)| !["pause partner\n", "partner one\n", "partner two\n"].contains(&f.git.commit_info(replayed).unwrap().message.as_str())));
    let one = f.git.commit_info(&entries[0].1).unwrap();
    let bridge_one = f.git.commit_info(&entries[1].1).unwrap();
    let two = f.git.commit_info(&entries[2].1).unwrap();
    let bridge_two = f.git.commit_info(&entries[3].1).unwrap();
    let last = f.git.commit_info(&tip).unwrap();
    assert_eq!(one.parents, vec![onto.clone()]);
    assert_eq!(bridge_one.parents, vec![entries[0].1.clone(), p1]);
    assert_eq!(two.parents, vec![entries[1].1.clone()]);
    assert_eq!(bridge_two.parents, vec![entries[2].1.clone(), p2]);
    assert_eq!(last.parents, vec![entries[3].1.clone()]);
    assert_eq!(bridge_one.tree, f.tree(&[("a", b"base"), ("x", b"1"), ("z", b"keep")]));
    assert_eq!(bridge_two.tree, f.tree(&[("a", b"base"), ("x", b"1"), ("y", b"2"), ("z", b"keep")]));
    let expected = f.tree(&[("a", b"base"), ("w", b"3"), ("x", b"1"), ("y", b"2"), ("z", b"keep")]);
    assert_eq!(f.git.merge_tree(&onto, None, &c3, &onto).unwrap(), MergeTreeOutcome::Clean(expected.clone()));
    assert_eq!(last.tree, expected);
}

#[test]
fn clean_range_of_two_maps_each_commit_to_its_replayed_commit_and_the_last_to_the_tip() {
    let f = Fixture::new();
    let base = f.commit(&[("file", b"base\n")], &[], "base\n", &author("Base", "1700000000 +0000"));
    let first_message = "first change\n\nWuji-Change-Id: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\nWuji-Zone: topic\n";
    let first = f.commit(&[("file", b"topic\n")], &[&base], first_message, &author("Zoë Ångström", "1700000100 -0530"));
    let second = f.commit(&[("file", b"topic\n"), ("second", b"second payload\n")], &[&first], "second change\n", &author("Second", "1700000200 +0930"));
    let onto = f.commit(&[("file", b"base\n"), ("upstream", b"upstream payload\n")], &[&base], "onto\n", &author("Upstream", "1700000300 +0000"));
    f.anchor(&onto, &second);
    let before = f.refs();
    let out = mapped(&f, &base, &onto).unwrap();
    assert_mapped_one_by_one(&f, &out, &onto);
    let tip = clean(&out.result);
    let pairs = pairs(&out);
    assert_eq!(pairs.len(), 2);
    assert_eq!((pairs[0].0.clone(), pairs[1].0.clone()), (first.clone(), second.clone()), "oldest first");
    assert_eq!(pairs[1].1, tip, "the last entry is the Clean tip");
    let one = f.git.commit_info(&pairs[0].1).unwrap();
    assert_eq!(one.parents, vec![onto.clone()]);
    assert_eq!(one.message, first_message);
    assert_eq!(one.author, author("Zoë Ångström", "1700000100 -0530"));
    assert_eq!(one.tree, f.tree(&[("file", b"topic\n"), ("upstream", b"upstream payload\n")]));
    let two = f.git.commit_info(&tip).unwrap();
    assert_eq!(two.parents, vec![pairs[0].1.clone()]);
    assert_eq!(two.message, "second change\n");
    assert_eq!(two.author, author("Second", "1700000200 +0930"));
    assert_eq!(two.tree, f.tree(&[("file", b"topic\n"), ("second", b"second payload\n"), ("upstream", b"upstream payload\n")]));
    assert_ne!(pairs[0].1, first);
    assert_eq!(f.refs(), before);
}

#[test]
fn emptied_first_commit_maps_to_onto_and_the_next_commit_sits_on_onto() {
    let f = Fixture::new();
    let base = f.commit(&[("file", b"base\n")], &[], "base\n", &author("Base", "1700000000 +0000"));
    let onto = f.commit(&[("file", b"base\n"), ("u", b"shared\n")], &[&base], "onto\n", &author("Upstream", "1700000400 +0000"));
    let emptied = f.commit(&[("file", b"base\n"), ("u", b"shared\n")], &[&base], "emptied first\n", &author("First", "1700000100 +0000"));
    let real = f.commit(&[("file", b"base\n"), ("u", b"shared\n"), ("t", b"topic\n")], &[&emptied], "real second\n", &author("Second", "1700000200 +0000"));
    f.anchor(&onto, &real);
    let before = f.refs();
    let out = mapped(&f, &base, &onto).unwrap();
    let tip = clean(&out.result);
    assert_eq!(pairs(&out), vec![(emptied, onto.clone()), (real, tip.clone())]);
    let info = f.git.commit_info(&tip).unwrap();
    assert_eq!(info.parents, vec![onto.clone()]);
    assert_eq!(info.message, "real second\n");
    assert_eq!(info.author, author("Second", "1700000200 +0000"));
    assert_eq!(info.tree, f.tree(&[("file", b"base\n"), ("u", b"shared\n"), ("t", b"topic\n")]));
    assert_eq!(f.refs(), before);
    assert_mapped_one_by_one(&f, &out, &onto);
}

#[test]
fn emptied_middle_commit_maps_to_the_previous_replayed_commit() {
    let f = Fixture::new();
    let base = f.commit(&[("file", b"base\n")], &[], "base\n", &author("Base", "1700000000 +0000"));
    let onto = f.commit(&[("file", b"base\n"), ("u", b"shared\n")], &[&base], "onto\n", &author("Upstream", "1700000400 +0000"));
    let one = f.commit(&[("file", b"base\n"), ("t", b"one\n")], &[&base], "real first\n", &author("First", "1700000100 +0000"));
    let two = f.commit(&[("file", b"base\n"), ("t", b"one\n"), ("u", b"shared\n")], &[&one], "emptied middle\n", &author("Second", "1700000200 +0000"));
    let three = f.commit(&[("file", b"base\n"), ("t", b"one\n"), ("u", b"shared\n"), ("v", b"three\n")], &[&two], "real third\n", &author("Third", "1700000300 +0000"));
    f.anchor(&onto, &three);
    let before = f.refs();
    let out = mapped(&f, &base, &onto).unwrap();
    assert_mapped_one_by_one(&f, &out, &onto);
    let tip = clean(&out.result);
    let pairs = pairs(&out);
    assert_eq!(pairs.len(), 3);
    let first_replayed = pairs[0].1.clone();
    assert_eq!(pairs, vec![(one, first_replayed.clone()), (two, first_replayed.clone()), (three, tip.clone())]);
    let first_info = f.git.commit_info(&first_replayed).unwrap();
    assert_eq!(first_info.parents, vec![onto.clone()]);
    assert_eq!(first_info.message, "real first\n");
    assert_eq!(first_info.tree, f.tree(&[("file", b"base\n"), ("t", b"one\n"), ("u", b"shared\n")]));
    let tip_info = f.git.commit_info(&tip).unwrap();
    assert_eq!(tip_info.parents, vec![first_replayed]);
    assert_eq!(tip_info.message, "real third\n");
    assert_eq!(tip_info.author, author("Third", "1700000300 +0000"));
    assert_eq!(tip_info.tree, f.tree(&[("file", b"base\n"), ("t", b"one\n"), ("u", b"shared\n"), ("v", b"three\n")]));
    assert_eq!(f.refs(), before);
}

#[test]
fn emptied_last_commit_maps_to_the_previous_replayed_commit_which_is_the_tip() {
    let f = Fixture::new();
    let base = f.commit(&[("file", b"base\n")], &[], "base\n", &author("Base", "1700000000 +0000"));
    let onto = f.commit(&[("file", b"base\n"), ("u", b"shared\n")], &[&base], "onto\n", &author("Upstream", "1700000400 +0000"));
    let one = f.commit(&[("file", b"base\n"), ("t", b"one\n")], &[&base], "real first\n", &author("First", "1700000100 +0000"));
    let two = f.commit(&[("file", b"base\n"), ("t", b"one\n"), ("u", b"shared\n")], &[&one], "emptied last\n", &author("Second", "1700000200 +0000"));
    f.anchor(&onto, &two);
    let before = f.refs();
    let out = mapped(&f, &base, &onto).unwrap();
    let tip = clean(&out.result);
    assert_eq!(pairs(&out), vec![(one, tip.clone()), (two, tip.clone())]);
    let info = f.git.commit_info(&tip).unwrap();
    assert_eq!(info.parents, vec![onto.clone()]);
    assert_eq!(info.message, "real first\n");
    assert_eq!(info.author, author("First", "1700000100 +0000"));
    assert_eq!(info.tree, f.tree(&[("file", b"base\n"), ("t", b"one\n"), ("u", b"shared\n")]));
    assert_eq!(f.refs(), before);
    assert_mapped_one_by_one(&f, &out, &onto);
}

#[test]
fn every_commit_dropped_is_clean_onto_and_every_entry_maps_to_onto() {
    let f = Fixture::new();
    let base = f.commit(&[("file", b"base\n")], &[], "base\n", &author("Base", "1700000000 +0000"));
    let onto = f.commit(&[("file", b"base\n"), ("u", b"shared\n"), ("v", b"also shared\n")], &[&base], "onto\n", &author("Upstream", "1700000400 +0000"));
    let one = f.commit(&[("file", b"base\n"), ("u", b"shared\n")], &[&base], "emptied one\n", &author("First", "1700000100 +0000"));
    let two = f.commit(&[("file", b"base\n"), ("u", b"shared\n"), ("v", b"also shared\n")], &[&one], "emptied two\n", &author("Second", "1700000200 +0000"));
    f.anchor(&onto, &two);
    let before = f.refs();
    let out = mapped(&f, &base, &onto).unwrap();
    assert_eq!(out.result, ReplayResult::Clean(onto.clone()));
    assert_eq!(pairs(&out), vec![(one, onto.clone()), (two, onto.clone())]);
    assert_eq!(f.refs(), before);
    assert_mapped_one_by_one(&f, &out, &onto);
}

#[test]
fn already_empty_source_commit_is_kept_as_a_new_commit_with_its_parents_tree() {
    let f = Fixture::new();
    let base = f.commit(&[("file", b"base\n")], &[], "base\n", &author("Base", "1700000000 +0000"));
    let onto = f.commit(&[("file", b"base\n"), ("upstream", b"up\n")], &[&base], "onto\n", &author("Upstream", "1700000400 +0000"));
    let one = f.commit(&[("file", b"topic\n")], &[&base], "real first\n", &author("First", "1700000100 +0000"));
    let two = f.commit(&[("file", b"topic\n")], &[&one], "empty at source\n", &author("Second", "1700000200 +0000"));
    f.anchor(&onto, &two);
    let before = f.refs();
    let out = mapped(&f, &base, &onto).unwrap();
    assert_mapped_one_by_one(&f, &out, &onto);
    let tip = clean(&out.result);
    let pairs = pairs(&out);
    assert_eq!(pairs.len(), 2);
    assert_eq!((pairs[0].0.clone(), pairs[1].0.clone()), (one, two));
    assert_eq!(pairs[1].1, tip);
    assert_ne!(pairs[1].1, pairs[0].1, "the empty source commit is kept");
    let first = f.git.commit_info(&pairs[0].1).unwrap();
    assert_eq!(first.parents, vec![onto.clone()]);
    assert_eq!(first.tree, f.tree(&[("file", b"topic\n"), ("upstream", b"up\n")]));
    let kept = f.git.commit_info(&tip).unwrap();
    assert_eq!(kept.parents, vec![pairs[0].1.clone()]);
    assert_eq!(kept.tree, f.tree(&[("file", b"topic\n"), ("upstream", b"up\n")]));
    assert_eq!(kept.message, "empty at source\n");
    assert_eq!(kept.author, author("Second", "1700000200 +0000"));
    assert_eq!(f.refs(), before);
}

#[test]
fn empty_range_is_clean_onto_with_no_entries() {
    let f = Fixture::new();
    let base = f.commit(&[("file", b"base\n")], &[], "base\n", &author("Base", "1700000000 +0000"));
    let onto = f.commit(&[("file", b"onto\n")], &[&base], "onto\n", &author("Upstream", "1700000400 +0000"));
    f.anchor(&onto, &base);
    let before = f.refs();
    let out = mapped(&f, &base, &onto).unwrap();
    assert_eq!(out.result, ReplayResult::Clean(onto.clone()));
    assert!(out.mapped.is_empty());
    assert_eq!(f.refs(), before);
}

#[test]
fn conflict_at_the_second_of_three_maps_only_the_first_and_matches_replays_conflict() {
    let f = Fixture::new();
    let base = f.commit(&[("log.txt", b"base\n")], &[], "base\n", &author("Base", "1700000000 +0000"));
    let first = f.commit(&[("log.txt", b"base\n"), ("clean", b"first replayed\n")], &[&base], "clean first\n", &author("First", "1700000100 +0000"));
    let bad = f.commit(&[("log.txt", b"topic\n"), ("clean", b"first replayed\n")], &[&first], "conflict second\n", &author("Second", "1700000200 +0000"));
    let last = f.commit(&[("log.txt", b"topic\n"), ("clean", b"first replayed\n"), ("later", b"must wait\n")], &[&bad], "remaining third\n", &author("Third", "1700000300 +0000"));
    let onto = f.commit(&[("log.txt", b"onto\n")], &[&base], "onto\n", &author("Upstream", "1700000400 +0000"));
    f.anchor(&onto, &last);
    let before = (f.refs(), f.files.tree());
    let out = mapped(&f, &base, &onto).unwrap();
    assert_mapped_one_by_one(&f, &out, &onto);
    let replayed_tip = match out.result.clone() {
        ReplayResult::Conflicted { commit, replayed_tip, remaining, tree, files } => {
            assert_eq!(commit, bad.clone());
            assert_eq!(remaining, vec![last.clone()]);
            assert_eq!(files, vec![PathBuf::from("log.txt")]);
            assert_eq!(f.blob(&tree, "clean"), b"first replayed\n");
            let merged = f.git.merge_tree(&onto, Some(&first), &replayed_tip, &bad).unwrap();
            assert_eq!(merged, MergeTreeOutcome::Conflicted { tree, files });
            replayed_tip
        }
        other => panic!("expected named conflict: {other:?}"),
    };
    assert_eq!(pairs(&out), vec![(first, replayed_tip.clone())]);
    let replayed = f.git.commit_info(&replayed_tip).unwrap();
    assert_eq!(replayed.parents, vec![onto.clone()]);
    assert_eq!(replayed.message, "clean first\n");
    assert_eq!(replayed.tree, f.tree(&[("log.txt", b"onto\n"), ("clean", b"first replayed\n")]));
    match support::replayed(&f, &base, &onto) {
        ReplayResult::Conflicted { commit, replayed_tip: other_tip, remaining, files, .. } => {
            assert_eq!((commit, remaining, files), (bad, vec![last], vec![PathBuf::from("log.txt")]));
            assert_eq!(shape(&f, &other_tip, &onto), shape(&f, &replayed_tip, &onto));
        }
        other => panic!("replay must name the same conflict: {other:?}"),
    }
    assert_eq!((f.refs(), f.files.tree()), before);
}

#[test]
fn replay_and_replay_mapped_give_the_same_chain_of_trees_messages_and_authors() {
    for (name, keep_emptied) in [("native", false), ("fall-back", true)] {
        let f = Fixture::new();
        let base = f.commit(&[("file", b"base\n")], &[], "base\n", &author("Base", "1700000000 +0000"));
        let onto_files: &[(&str, &[u8])] = &[("file", b"base\n"), ("u", b"shared\n")];
        let onto = f.commit(onto_files, &[&base], "onto\n", &author("Upstream", "1700000500 +0000"));
        let one = f.commit(onto_files, &[&base], "emptied one\n", &author("First", "1700000100 +0000"));
        let two_files: &[(&str, &[u8])] = &[("file", b"base\n"), ("u", b"shared\n"), ("t", b"two\n")];
        let two = f.commit(two_files, &[&one], "real two\n", &author("Second", "1700000200 -0530"));
        let three = f.commit(two_files, &[&two], "empty three\n", &author("Third", "1700000300 +0000"));
        let four_files: &[(&str, &[u8])] = &[("file", b"base\n"), ("u", b"shared\n"), ("t", b"two\n"), ("w", b"four\n")];
        let four_message = "real four\n\nWuji-Request: request-1\n";
        let four = f.commit(four_files, &[&three], four_message, &author("Fourth", "1700000400 +0930"));
        f.anchor(&onto, &four);
        if keep_emptied {
            f.git.keep_emptied();
        }
        let before = f.refs();
        let out = mapped(&f, &base, &onto).unwrap();
        assert_mapped_one_by_one(&f, &out, &onto);
        let mapped_tip = clean(&out.result);
        let replay_tip = match support::replayed(&f, &base, &onto) {
            ReplayResult::Clean(id) => id,
            other => panic!("expected clean replay, {name}: {other:?}"),
        };
        let expected = vec![
            (f.tree(two_files), "real two\n".to_string(), author("Second", "1700000200 -0530")),
            (f.tree(two_files), "empty three\n".to_string(), author("Third", "1700000300 +0000")),
            (f.tree(four_files), four_message.to_string(), author("Fourth", "1700000400 +0930")),
        ];
        assert_eq!(shape(&f, &mapped_tip, &onto), expected, "replay_mapped, {name}");
        assert_eq!(shape(&f, &replay_tip, &onto), expected, "replay, {name}");
        let pairs = pairs(&out);
        assert_eq!(pairs.len(), 4, "{name}");
        let (after_two, after_three) = (pairs[1].1.clone(), pairs[2].1.clone());
        assert_ne!(after_two, after_three, "the source-empty commit is kept, {name}");
        assert_eq!(pairs, vec![(one, onto.clone()), (two, after_two), (three, after_three), (four, mapped_tip)], "{name}");
        assert_eq!(f.refs(), before, "{name}");
    }
}

#[test]
fn by_id_chain_keeps_source_empty_and_maps_each_running_tip() {
    let f = Fixture::new();
    let base = f.commit(&[("file", b"base\n")], &[], "base\n", &author("Base", "1700000000 +0000"));
    let onto = f.commit(&[("file", b"base\n"), ("u", b"shared\n")], &[&base], "onto\n", &author("Upstream", "1700000500 +0000"));
    let one = f.commit(&[("file", b"base\n"), ("u", b"shared\n")], &[&base], "emptied one\n", &author("First", "1700000100 +0000"));
    let two_files: &[(&str, &[u8])] = &[("file", b"base\n"), ("u", b"shared\n"), ("t", b"two\n")];
    let two = f.commit(two_files, &[&one], "real two\n", &author("Second", "1700000200 -0530"));
    let three = f.commit(two_files, &[&two], "empty three\n", &author("Third", "1700000300 +0000"));
    let four_files: &[(&str, &[u8])] = &[("file", b"base\n"), ("u", b"shared\n"), ("t", b"two\n"), ("w", b"four\n")];
    let four = f.commit(four_files, &[&three], "real four\n", &author("Fourth", "1700000400 +0930"));
    f.set_ref(MAIN, &onto);
    let before = f.refs();
    let out = mapped_by_id(&f, &base, &four, &onto).unwrap();
    assert_mapped_one_by_one(&f, &out, &onto);
    let tip = clean(&out.result);
    let pairs = pairs(&out);
    assert_eq!(pairs.len(), 4);
    let x = pairs[1].1.clone();
    let y = pairs[2].1.clone();
    assert_ne!(x, y);
    assert_eq!(pairs, vec![(one, onto.clone()), (two, x.clone()), (three, y.clone()), (four, tip.clone())]);
    assert_eq!(f.git.commit_info(&y).unwrap().parents, vec![x]);
    assert_eq!(shape(&f, &tip, &onto), vec![
        (f.tree(two_files), "real two\n".into(), author("Second", "1700000200 -0530")),
        (f.tree(two_files), "empty three\n".into(), author("Third", "1700000300 +0000")),
        (f.tree(four_files), "real four\n".into(), author("Fourth", "1700000400 +0930")),
    ]);
    assert_eq!(f.refs(), before);
}

#[test]
fn by_id_dropped_and_empty_ranges_are_clean_onto() {
    for empty in [false, true] {
        let f = Fixture::new();
        let base = f.commit(&[("file", b"base\n")], &[], "base\n", &author("Base", "1700000000 +0000"));
        let onto = f.commit(&[("file", b"base\n"), ("u", b"shared\n"), ("v", b"shared too\n")], &[&base], "onto\n", &author("Upstream", "1700000400 +0000"));
        let one = f.commit(&[("file", b"base\n"), ("u", b"shared\n")], &[&base], "one\n", &author("First", "1700000100 +0000"));
        let two = f.commit(&[("file", b"base\n"), ("u", b"shared\n"), ("v", b"shared too\n")], &[&one], "two\n", &author("Second", "1700000200 +0000"));
        f.set_ref(MAIN, &onto);
        let before = f.refs();
        let out = mapped_by_id(&f, &base, if empty { &base } else { &two }, &onto).unwrap();
        assert_eq!(out.result, ReplayResult::Clean(onto.clone()), "empty={empty}");
        assert_eq!(pairs(&out), if empty { vec![] } else { vec![(one, onto.clone()), (two, onto.clone())] }, "empty={empty}");
        assert_eq!(f.refs(), before, "empty={empty}");
    }
}

#[test]
fn by_id_conflict_maps_only_preceding_commits() {
    let f = Fixture::new();
    let base = f.commit(&[("log.txt", b"base\n")], &[], "base\n", &author("Base", "1700000000 +0000"));
    let first = f.commit(&[("log.txt", b"base\n"), ("clean", b"first replayed\n")], &[&base], "clean first\n", &author("First", "1700000100 +0000"));
    let bad = f.commit(&[("log.txt", b"topic\n"), ("clean", b"first replayed\n")], &[&first], "conflict second\n", &author("Second", "1700000200 +0000"));
    let last = f.commit(&[("log.txt", b"topic\n"), ("clean", b"first replayed\n"), ("later", b"must wait\n")], &[&bad], "remaining third\n", &author("Third", "1700000300 +0000"));
    let onto = f.commit(&[("log.txt", b"onto\n")], &[&base], "onto\n", &author("Upstream", "1700000400 +0000"));
    f.set_ref(MAIN, &onto);
    let before = f.refs();
    let out = mapped_by_id(&f, &base, &last, &onto).unwrap();
    assert_mapped_one_by_one(&f, &out, &onto);
    match &out.result {
        ReplayResult::Conflicted { commit, replayed_tip, remaining, tree, files } => {
            assert_eq!(commit, &bad);
            assert_eq!(remaining, &vec![last]);
            assert_eq!(files, &vec![PathBuf::from("log.txt")]);
            assert_eq!(pairs(&out), vec![(first, replayed_tip.clone())]);
            assert_eq!(f.blob(tree, "clean"), b"first replayed\n");
        }
        other => panic!("expected conflict: {other:?}"),
    }
    assert_eq!(f.refs(), before);
}

#[test]
fn by_id_refuses_non_commits_and_checks_onto_first() {
    for case in ["missing", "tree", "blob", "onto"] {
        let f = Fixture::new();
        let tree = f.tree(&[("file", b"base\n")]);
        let base = f.commit(&[("file", b"base\n")], &[], "base\n", &author("Base", "1700000000 +0000"));
        let onto = f.commit(&[("file", b"onto\n")], &[&base], "onto\n", &author("Upstream", "1700000400 +0000"));
        let missing = Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap();
        let missing_onto = Oid::parse("abcdef0123456789abcdef0123456789abcdef01").unwrap();
        let blob = f.blob_id(&base, "file");
        let tip = match case { "tree" => &tree, "blob" => &blob, _ => &missing };
        f.set_ref(MAIN, &onto);
        let before = f.refs();
        let merge_failure = GitError::refusal(vec![], "merge refused");
        f.git.fail_once("merge_tree", merge_failure.clone());
        let expected = if case == "onto" { JoinError::OntoMissing(missing_onto.clone()) } else { JoinError::TipMissing(tip.to_string()) };
        let result = mapped_by_id(&f, &base, tip, if case == "onto" { &missing_onto } else { &onto });
        assert_eq!(result.unwrap_err(), expected, "case={case}");
        assert_eq!(f.git.merge_tree(&onto, None, &base, &onto).unwrap_err(), merge_failure, "case={case}");
        assert_eq!(f.refs(), before, "case={case}");
    }
}

#[test]
fn replay_mapped_never_asks_git_to_replay_and_merges_only_a_non_empty_range() {
    for by_id in [false, true] {
        for empty in [false, true] {
            let f = Fixture::new();
            let base = f.commit(&[("file", b"base\n")], &[], "base\n", &author("Base", "1700000000 +0000"));
            let onto = f.commit(&[("file", b"base\n"), ("upstream", b"up\n")], &[&base], "onto\n", &author("Upstream", "1700000400 +0000"));
            let topic = f.commit(&[("file", b"topic\n")], &[&base], "topic\n", &author("Topic", "1700000100 +0000"));
            let tip = if empty { &base } else { &topic };
            f.anchor(&onto, tip);
            let replay_failure = GitError::refusal(vec![], "replay refused");
            let merge_failure = GitError::refusal(vec![], "merge refused");
            f.git.fail_once("replay", replay_failure.clone());
            f.git.fail_once("replay_available", replay_failure.clone());
            f.git.fail_once("merge_tree", merge_failure.clone());
            let result = if by_id { mapped_by_id(&f, &base, tip, &onto) } else { mapped(&f, &base, &onto) };
            let case = format!("by_id={by_id}, empty={empty}");
            if empty {
                assert_eq!(result.unwrap().result, ReplayResult::Clean(onto.clone()), "{case}");
                assert_eq!(f.git.merge_tree(&onto, None, &base, &onto).unwrap_err(), merge_failure, "{case}");
            } else {
                assert_eq!(result.unwrap_err(), JoinError::Git(merge_failure), "{case}");
            }
            assert_eq!(f.git.replay_available().unwrap_err(), replay_failure, "{case}");
            assert_eq!(f.git.replay(&onto, &onto, &base, TOPIC).unwrap_err(), replay_failure, "{case}");
        }
    }
}

#[test]
fn remembered_resolution_applies_only_to_replay_not_mapped() {
    let f = Fixture::new();
    let base = f.commit(&[("file", b"base\n")], &[], "base\n", &author("Base", "1700000000 +0000"));
    let tip = f.commit(&[("file", b"topic\n")], &[&base], "topic\n", &author("Topic", "1700000100 +0000"));
    let onto = f.commit(&[("file", b"onto\n")], &[&base], "onto\n", &author("Onto", "1700000200 +0000"));
    let resolved = f.tree(&[("file", b"resolved\n")]);
    f.anchor(&onto, &tip);
    let key = format!("{}-{}-{}", f.blob_id(&base, "file"), f.blob_id(&onto, "file"), f.blob_id(&tip, "file"));
    let entry = f.git.common_dir().unwrap().join("wuji").join("resolutions").join(key);
    f.files.write_whole(&entry, format!("{}\n", f.blob_id(&resolved, "file")).as_bytes()).unwrap();
    let by_ref = mapped(&f, &base, &onto).unwrap();
    let by_id = mapped_by_id(&f, &base, &tip, &onto).unwrap();
    assert!(matches!(by_ref.result, ReplayResult::Conflicted { .. }));
    assert!(matches!(by_id.result, ReplayResult::Conflicted { .. }));
    let result = support::replayed(&f, &base, &onto);
    let ReplayResult::Clean(applied) = result else { panic!("expected the remembered resolution to apply: {result:?}") };
    assert_eq!(f.blob(&applied, "file"), b"resolved\n");
}
