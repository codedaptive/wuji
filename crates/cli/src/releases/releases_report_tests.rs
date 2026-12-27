// codechi:test zut
use super::{releases_report, LineRoleView, LineView, ReleasesView, StoreIdView};
use verbs::report::{
    ExitCode,
    OutValue::{self, Bool, List, Null, Text},
};

const POLICY: &str = "1111111111111111111111111111111111111111";
const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";

fn store(store: &str, id: Option<&str>) -> StoreIdView {
    StoreIdView { store: store.into(), id: id.map(str::to_string) }
}

fn role(role: &str, name: &str, stores: Vec<StoreIdView>) -> LineRoleView {
    LineRoleView { role: role.into(), name: name.into(), stores }
}

fn object(members: Vec<(&str, OutValue)>) -> OutValue {
    OutValue::Object(members.into_iter().map(|(name, value)| (name.to_string(), value)).collect())
}

#[test]
fn releases_report_cases() {
    let whole = LineView {
        version: "1.3".into(),
        whole: true,
        roles: vec![
            role("develop", "develop-1.3.x", vec![store("local", Some(A)), store("origin", Some(A))]),
            role("candidate", "candidate-1.3.x", vec![store("local", Some(B)), store("origin", Some(B))]),
        ],
    };
    let not_whole = LineView {
        version: "1.2".into(),
        whole: false,
        roles: vec![role("develop", "develop-1.2.x", vec![store("origin", Some(C)), store("local", None)])],
    };
    let whole_json = object(vec![
        ("version", Text("1.3".into())),
        ("whole", Bool(true)),
        ("roles", List(vec![
            object(vec![
                ("role", Text("develop".into())),
                ("name", Text("develop-1.3.x".into())),
                ("stores", List(vec![
                    object(vec![("store", Text("local".into())), ("id", Text(A.into()))]),
                    object(vec![("store", Text("origin".into())), ("id", Text(A.into()))]),
                ])),
            ]),
            object(vec![
                ("role", Text("candidate".into())),
                ("name", Text("candidate-1.3.x".into())),
                ("stores", List(vec![
                    object(vec![("store", Text("local".into())), ("id", Text(B.into()))]),
                    object(vec![("store", Text("origin".into())), ("id", Text(B.into()))]),
                ])),
            ]),
        ])),
    ]);
    let not_whole_json = object(vec![
        ("version", Text("1.2".into())),
        ("whole", Bool(false)),
        ("roles", List(vec![object(vec![
            ("role", Text("develop".into())),
            ("name", Text("develop-1.2.x".into())),
            ("stores", List(vec![
                object(vec![("store", Text("origin".into())), ("id", Text(C.into()))]),
                object(vec![("store", Text("local".into())), ("id", Null)]),
            ])),
        ])])),
    ]);
    for (case, given, text, next, json) in [
        (
            "no lines",
            vec![],
            vec!["policy commit 1111111111111111111111111111111111111111", "no release lines found"],
            "ccwuji add-release --feature --actor <name>",
            vec![],
        ),
        (
            "a whole line",
            vec![whole.clone()],
            vec![
                "policy commit 1111111111111111111111111111111111111111",
                "1.3 whole",
                "develop develop-1.3.x: local aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, \
                 origin aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "candidate candidate-1.3.x: local bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, \
                 origin bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            ],
            "nothing to do",
            vec![whole_json.clone()],
        ),
        (
            "a not-whole line with an absent id, then a whole line, in the order given",
            vec![not_whole, whole],
            vec![
                "policy commit 1111111111111111111111111111111111111111",
                "1.2 not whole",
                "develop develop-1.2.x: origin cccccccccccccccccccccccccccccccccccccccc, local absent",
                "1.3 whole",
                "develop develop-1.3.x: local aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, \
                 origin aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                "candidate candidate-1.3.x: local bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb, \
                 origin bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            ],
            "nothing to do",
            vec![not_whole_json, whole_json],
        ),
    ] {
        let report = releases_report(&ReleasesView { policy_commit: POLICY.into(), lines: given });
        assert_eq!(report.verb, "releases", "{case}");
        assert_eq!(report.exit, ExitCode::Done, "{case}");
        assert_eq!(report.outcome, "listed", "{case}");
        assert_eq!(report.owner, None, "{case}");
        assert_eq!(report.lines, text, "{case}");
        assert_eq!(report.next, next, "{case}");
        assert_eq!(
            report.fields,
            [("policy_commit".to_string(), Text(POLICY.into())), ("lines".to_string(), List(json))],
            "{case}"
        );
    }
}
