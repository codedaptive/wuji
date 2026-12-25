use std::collections::HashMap;

use wuji_types::{GitError, Oid};

use super::{
    plan_line, CopyVerdict as V, IdSource, JudgedCopy, JudgedStore, LineDecision as D, LineInput, LineRead, LineRole,
    PinnedRole, Relation as R, ReleaseStore, Seen, StoreRead, UnfinishedPlan,
};

const ROLES: [(&str, &str); 2] = [("develop", "develop-1.3.x"), ("candidate", "candidate-1.3.x")];
const AT: u64 = 1700;
const NO: [Option<char>; 2] = [None, None];
const PLAN: &[(&str, char)] = &[("develop", 'a'), ("candidate", 'b')];

type Copy3 = [(char, Option<char>, V); 2];

struct Row {
    name: &'static str,
    read: [[Option<char>; 2]; 3],
    given: Option<[char; 2]>,
    defaults: Option<Vec<PinnedRole>>,
    plan: Option<&'static [(&'static str, char)]>,
    relations: &'static [(char, char, R)],
    want: D,
}

fn id(c: char) -> Oid {
    Oid::parse(&c.to_string().repeat(40)).unwrap()
}

fn stores() -> [ReleaseStore; 3] {
    [ReleaseStore::Local, ReleaseStore::Remote("origin".to_string()), ReleaseStore::Remote("backup".to_string())]
}

fn judged(rows: [Copy3; 3]) -> Vec<JudgedStore> {
    stores()
        .into_iter()
        .zip(rows)
        .map(|(store, copies)| JudgedStore {
            store,
            copies: ROLES
                .iter()
                .zip(copies)
                .map(|((role, branch), (reference, found, verdict))| JudgedCopy {
                    role: role.to_string(),
                    branch: branch.to_string(),
                    reference: id(reference),
                    found: found.map(id),
                    verdict,
                })
                .collect(),
        })
        .collect()
}

fn pins(rows: [(char, IdSource); 2]) -> Vec<PinnedRole> {
    ROLES.iter().zip(rows).map(|((role, _), (c, source))| PinnedRole { role: role.to_string(), id: id(c), source }).collect()
}

fn kept(a: char, b: char) -> Vec<PinnedRole> {
    pins([(a, IdSource::UnfinishedPlan { at: AT }), (b, IdSource::UnfinishedPlan { at: AT })])
}

fn new_in_run(a: char, b: char) -> Vec<PinnedRole> {
    pins([(a, IdSource::NewInRun), (b, IdSource::NewInRun)])
}

fn at_base(a: char, b: char) -> Vec<PinnedRole> {
    pins([(a, IdSource::Base { branch: "develop".to_string() }), (b, IdSource::Base { branch: "develop".to_string() })])
}

fn given_ids(a: char, b: char) -> Vec<PinnedRole> {
    pins([(a, IdSource::Given), (b, IdSource::Given)])
}

fn record(a: char, b: char) -> Vec<PinnedRole> {
    pins([(a, IdSource::LineRecord), (b, IdSource::LineRecord)])
}

fn present(a: char, b: char) -> Copy3 {
    [(a, Some(a), V::Present), (b, Some(b), V::Present)]
}

fn create(a: char, b: char) -> Copy3 {
    [(a, None, V::Create), (b, None, V::Create)]
}

fn row(name: &'static str, read: [[Option<char>; 2]; 3], want: D) -> Row {
    Row { name, read, given: None, defaults: None, plan: None, relations: &[], want }
}

fn run(row: &Row) -> D {
    let roles: Vec<LineRole> =
        ROLES.iter().map(|(role, branch)| LineRole { role: role.to_string(), branch: branch.to_string() }).collect();
    let stores = stores().into_iter().zip(row.read);
    let read = LineRead {
        stores: stores.map(|(store, ids)| StoreRead { store, ids: ids.iter().map(|c| c.map(id)).collect() }).collect(),
    };
    let given = row.given.map(|[a, b]| given_ids(a, b));
    let plan = row.plan.map(|starts| UnfinishedPlan {
        op_id: "op-plan".to_string(),
        at: AT,
        policy_commit: id('9'),
        remotes: vec!["origin".to_string(), "backup".to_string()],
        starts: starts.iter().map(|(role, c)| (role.to_string(), id(*c))).collect(),
    });
    let input = LineInput {
        roles: &roles,
        read: &read,
        given: given.as_deref(),
        defaults: row.defaults.as_deref(),
        plan: plan.as_ref(),
    };
    let table: HashMap<(Oid, Oid), R> = row.relations.iter().map(|(r, f, rel)| ((id(*r), id(*f)), *rel)).collect();
    let mut relate = |reference: Seen<'_>, found: Seen<'_>| -> Result<R, GitError> {
        let key = (reference.id.clone(), found.id.clone());
        Ok(*table.get(&key).unwrap_or_else(|| panic!("{}: relate({}, {}) not expected", row.name, key.0, key.1)))
    };
    plan_line(&input, &mut relate).unwrap()
}

fn with_plan() -> Vec<Row> {
    vec![
        Row { plan: Some(PLAN), ..row("plan: the record holding every branch at the plan's ids is AlreadyOpen, finishing it",
            [[Some('a'), Some('b')]; 3],
            D::AlreadyOpen { judged: judged([present('a', 'b'); 3]), starts: kept('a', 'b'), finishes: Some("op-plan".to_string()) }) },
        Row { plan: Some(PLAN), relations: &[('a', 'd', R::Ahead), ('b', 'e', R::Ahead)],
            ..row("plan: kept even when the record holds every branch; an absent copy is LinePartlyOpen",
            [NO, [Some('d'), Some('e')], [Some('d'), Some('e')]],
            D::PartlyOpen { pinned: kept('a', 'b'), judged: judged([create('d', 'e'), present('d', 'e'), present('d', 'e')]) }) },
        Row { plan: Some(PLAN), relations: &[('a', '1', R::Behind), ('1', 'a', R::Ahead)],
            ..row("plan rule 1: a record branch that does not contain the plan's id is PinConflict",
            [[Some('a'), Some('b')], [Some('1'), Some('b')], [Some('a'), Some('b')]],
            D::PinConflict {
                branch: "develop-1.3.x".to_string(),
                pinned: id('a'),
                found: id('1'),
                starts: kept('a', 'b'),
                judged: judged([
                    [('1', Some('a'), V::Present), ('b', Some('b'), V::Present)],
                    present('1', 'b'),
                    [('1', Some('a'), V::Present), ('b', Some('b'), V::Present)],
                ]),
            }) },
        Row { plan: Some(PLAN), relations: &[('a', '2', R::Diverged)],
            ..row("plan rule 2: with no record branch, a diverged copy is CopyConflict",
            [[Some('2'), None], NO, NO],
            D::CopyConflict {
                store: ReleaseStore::Local,
                branch: "develop-1.3.x".to_string(),
                planned: id('a'),
                found: id('2'),
                starts: kept('a', 'b'),
                judged: judged([[('a', Some('2'), V::Divergent), ('b', None, V::Create)], create('a', 'b'), create('a', 'b')]),
            }) },
        Row { plan: Some(PLAN), relations: &[('a', '1', R::Behind)],
            ..row("plan rule 2: a copy behind the plan's id is stale, never CopyConflict",
            [[Some('1'), Some('b')], NO, NO],
            D::PartlyOpen {
                pinned: kept('a', 'b'),
                judged: judged([[('a', Some('1'), V::Stale), ('b', Some('b'), V::Present)], create('a', 'b'), create('a', 'b')]),
            }) },
        Row { plan: Some(PLAN), relations: &[('a', 'd', R::Ahead)],
            ..row("plan rule 3: a copy ahead is present; nothing absent is AlreadyOpen",
            [[Some('d'), Some('b')], [Some('a'), Some('b')], [Some('a'), Some('b')]],
            D::AlreadyOpen {
                judged: judged([[('a', Some('d'), V::Present), ('b', Some('b'), V::Present)], present('a', 'b'), present('a', 'b')]),
                starts: kept('a', 'b'),
                finishes: Some("op-plan".to_string()),
            }) },
        Row { plan: Some(&[("develop", 'a')]), defaults: Some(new_in_run('c', 'c')),
            ..row("plan: a role the plan lacks takes the default, new in this run", [NO; 3],
            D::PartlyOpen {
                pinned: pins([('a', IdSource::UnfinishedPlan { at: AT }), ('c', IdSource::NewInRun)]),
                judged: judged([create('a', 'c'); 3]),
            }) },
        Row { plan: Some(&[("develop", 'a')]), ..row("plan: a role the plan lacks with no default is NoTag", [NO; 3], D::NoTag) },
    ]
}

fn without_plan() -> Vec<Row> {
    vec![
        row("no plan: the record holds every branch; absent copies are made at its ids",
            [NO, [Some('3'), Some('4')], [Some('3'), None]],
            D::Write {
                judged: judged([create('3', '4'), present('3', '4'), [('3', Some('3'), V::Present), ('4', None, V::Create)]]),
                starts: record('3', '4'),
            }),
        row("no plan: the record holds every branch and nothing is absent: AlreadyOpen",
            [[Some('3'), Some('4')]; 3],
            D::AlreadyOpen { judged: judged([present('3', '4'); 3]), starts: record('3', '4'), finishes: None }),
        Row { relations: &[('3', '2', R::Diverged), ('4', '1', R::Behind)],
            ..row("no plan: against the record, a diverged copy is divergent and one behind is stale; the line goes on",
            [[Some('2'), Some('1')], [Some('3'), Some('4')], [None, Some('4')]],
            D::Write {
                judged: judged([
                    [('3', Some('2'), V::Divergent), ('4', Some('1'), V::Stale)],
                    present('3', '4'),
                    [('3', None, V::Create), ('4', Some('4'), V::Present)],
                ]),
                starts: record('3', '4'),
            }) },
        Row { defaults: Some(new_in_run('c', 'c')), relations: &[('c', '8', R::Diverged)],
            ..row("no plan, record not whole: the record's id, else new in this run (a backup copy is not adopted)",
            [NO, [Some('3'), None], [None, Some('8')]],
            D::PartlyOpen {
                pinned: pins([('3', IdSource::LineRecord), ('c', IdSource::NewInRun)]),
                judged: judged([
                    create('3', 'c'),
                    [('3', Some('3'), V::Present), ('c', None, V::Create)],
                    [('3', None, V::Create), ('c', Some('8'), V::Divergent)],
                ]),
            }) },
        Row { defaults: Some(new_in_run('c', 'c')), relations: &[('4', '6', R::Behind)],
            ..row("no plan, record not whole: the local copy is adopted where the record lacks the branch",
            [[Some('5'), Some('6')], [None, Some('4')], NO],
            D::PartlyOpen {
                pinned: pins([('5', IdSource::LocalCopy), ('4', IdSource::LineRecord)]),
                judged: judged([
                    [('5', Some('5'), V::Present), ('4', Some('6'), V::Stale)],
                    [('5', None, V::Create), ('4', Some('4'), V::Present)],
                    create('5', '4'),
                ]),
            }) },
        row("no plan, record not whole: a role with no id anywhere and no default is NoTag",
            [NO, [Some('3'), None], NO], D::NoTag),
        Row { defaults: Some(new_in_run('c', 'c')),
            ..row("no plan, no store holds any: the first-ever line is made at the start ids",
            [NO; 3], D::Write { judged: judged([create('c', 'c'); 3]), starts: new_in_run('c', 'c') }) },
        Row { defaults: Some(at_base('c', 'c')),
            ..row("no plan, no store holds any: a first-ever line starting at base keeps base as its ids' source",
            [NO; 3], D::Write { judged: judged([create('c', 'c'); 3]), starts: at_base('c', 'c') }) },
        row("no plan, no store holds any, no default: NoTag", [NO; 3], D::NoTag),
    ]
}

fn pinned() -> Vec<Row> {
    vec![
        Row { given: Some(['a', 'b']), relations: &[('a', 'd', R::Ahead)],
            ..row("pin: a record id descending from P holds the pin; copies are judged and made at R",
            [[None, Some('b')], [Some('d'), Some('b')], [Some('d'), None]],
            D::Write {
                judged: judged([
                    [('d', None, V::Create), ('b', Some('b'), V::Present)],
                    present('d', 'b'),
                    [('d', Some('d'), V::Present), ('b', None, V::Create)],
                ]),
                starts: given_ids('a', 'b'),
            }) },
        Row { given: Some(['a', 'b']), relations: &[('a', '1', R::Behind)],
            ..row("pin: a record id behind P is PinConflict", [NO, [Some('1'), Some('b')], NO],
            D::PinConflict {
                branch: "develop-1.3.x".to_string(),
                pinned: id('a'),
                found: id('1'),
                starts: given_ids('a', 'b'),
                judged: judged([create('1', 'b'), present('1', 'b'), create('1', 'b')]),
            }) },
        Row { given: Some(['a', 'b']), relations: &[('a', 'f', R::Diverged), ('b', '2', R::Diverged)],
            ..row("pin: a rewritten record is PinConflict on the first role in policy order, record whole or not",
            [NO, [Some('f'), Some('2')], NO],
            D::PinConflict {
                branch: "develop-1.3.x".to_string(),
                pinned: id('a'),
                found: id('f'),
                starts: given_ids('a', 'b'),
                judged: judged([create('f', '2'), present('f', '2'), create('f', '2')]),
            }) },
        Row { given: Some(['a', 'b']), relations: &[('a', '7', R::Unknown), ('7', '8', R::Unknown)],
            ..row("pin: unknown ancestry passes the pin; a copy of unknown ancestry is unknown",
            [NO, [Some('7'), Some('b')], [Some('8'), Some('b')]],
            D::Write {
                judged: judged([create('7', 'b'), present('7', 'b'), [('7', Some('8'), V::Unknown), ('b', Some('b'), V::Present)]]),
                starts: given_ids('a', 'b'),
            }) },
        Row { given: Some(['a', 'b']), relations: &[('a', '1', R::Behind)],
            ..row("copy against P: one behind is stale and the record is made at P",
            [[Some('1'), Some('b')], NO, NO],
            D::Write {
                judged: judged([[('a', Some('1'), V::Stale), ('b', Some('b'), V::Present)], create('a', 'b'), create('a', 'b')]),
                starts: given_ids('a', 'b'),
            }) },
        Row { given: Some(['a', 'b']), relations: &[('a', '2', R::Diverged)],
            ..row("copy against P: one diverged is CopyConflict", [NO, NO, [Some('2'), None]],
            D::CopyConflict {
                store: ReleaseStore::Remote("backup".to_string()),
                branch: "develop-1.3.x".to_string(),
                planned: id('a'),
                found: id('2'),
                starts: given_ids('a', 'b'),
                judged: judged([create('a', 'b'), create('a', 'b'), [('a', Some('2'), V::Divergent), ('b', None, V::Create)]]),
            }) },
        Row { given: Some(['a', 'b']), plan: Some(PLAN),
            ..row("pinned, nothing absent, a plan logged: AlreadyOpen finishing it", [[Some('a'), Some('b')]; 3],
            D::AlreadyOpen { judged: judged([present('a', 'b'); 3]), starts: given_ids('a', 'b'), finishes: Some("op-plan".to_string()) }) },
        Row { given: Some(['a', 'b']),
            ..row("pinned, nothing absent, no plan: AlreadyOpen finishing nothing", [[Some('a'), Some('b')]; 3],
            D::AlreadyOpen { judged: judged([present('a', 'b'); 3]), starts: given_ids('a', 'b'), finishes: None }) },
    ]
}

fn conflict_order() -> Vec<Row> {
    vec![
        Row { given: Some(['a', 'b']), relations: &[('a', '2', R::Diverged), ('b', '1', R::Behind)],
            ..row("order: every role's pin is checked before any copy", [[Some('2'), None], [None, Some('1')], NO],
            D::PinConflict {
                branch: "candidate-1.3.x".to_string(),
                pinned: id('b'),
                found: id('1'),
                starts: given_ids('a', 'b'),
                judged: judged([
                    [('a', Some('2'), V::Divergent), ('1', None, V::Create)],
                    [('a', None, V::Create), ('1', Some('1'), V::Present)],
                    create('a', '1'),
                ]),
            }) },
        Row { given: Some(['a', 'b']), relations: &[('b', '5', R::Diverged), ('a', '2', R::Diverged)],
            ..row("order: copies store by store, then role by role", [[None, Some('5')], NO, [Some('2'), None]],
            D::CopyConflict {
                store: ReleaseStore::Local,
                branch: "candidate-1.3.x".to_string(),
                planned: id('b'),
                found: id('5'),
                starts: given_ids('a', 'b'),
                judged: judged([
                    [('a', None, V::Create), ('b', Some('5'), V::Divergent)],
                    create('a', 'b'),
                    [('a', Some('2'), V::Divergent), ('b', None, V::Create)],
                ]),
            }) },
    ]
}

#[test]
fn plan_line_decides_each_row_of_the_spec() {
    let rows = [with_plan(), without_plan(), pinned(), conflict_order()];
    let failures: Vec<String> = rows
        .iter()
        .flatten()
        .filter_map(|row| {
            let got = run(row);
            (got != row.want).then(|| format!("{}: got {got:?}", row.name))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
