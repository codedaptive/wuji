// codechi:test zut
use crate::{GitError, Oid, OplogError, ProtectedRef, RefMove};

#[test]
fn check_protected_moves() {
    #[derive(Debug, PartialEq)]
    enum Refusal<'a> {
        Git(&'a GitError),
        Protected(Option<&'a Oid>, &'a Oid),
    }
    use Refusal::{Git, Protected};

    let a = Oid::parse(&"a".repeat(40)).unwrap();
    let b = Oid::parse(&"b".repeat(40)).unwrap();
    let zero = Oid::parse(&"0".repeat(40)).unwrap();
    let guard = |name: &str, by: &str| ProtectedRef { refname: name.into(), by: by.into() };
    let protected = [guard("later", "local"), guard("main", "origin"), guard("main", "other")];
    let movement = |name: &str, new: &Oid| RefMove { refname: name.into(), old: None, new: new.clone() };
    let update = movement("main", &b);
    let error = GitError { args: vec![], code: Some(128), stderr: "failed".into() };
    for (case, moves, current, base, calls, expected) in [
        ("unguarded", vec![movement("topic", &b)], Ok(None), Ok(None), (0, 0), Ok(())),
        ("fast-forward", vec![update.clone()], Ok(Some(&a)), Ok(Some(&a)), (1, 1), Ok(())),
        ("create", vec![update.clone()], Ok(None), Ok(None), (1, 0), Ok(())),
        ("same", vec![update.clone()], Ok(Some(&b)), Ok(None), (1, 0), Ok(())),
        ("delete absent", vec![movement("main", &zero)], Ok(None), Ok(None), (1, 0),
            Err(Protected(None, &zero))),
        ("delete present", vec![movement("main", &zero)], Ok(Some(&a)), Ok(None), (1, 0),
            Err(Protected(Some(&a), &zero))),
        ("read error", vec![update.clone()], Err(&error), Ok(None), (1, 0), Err(Git(&error))),
        ("base error", vec![update.clone()], Ok(Some(&a)), Err(&error), (1, 1), Err(Git(&error))),
        ("backward stops", vec![update, movement("later", &a)], Ok(Some(&a)), Ok(Some(&b)),
            (1, 1), Err(Protected(Some(&a), &b))),
    ] {
        let (mut reads, mut bases) = (0, 0);
        let result = crate::check_protected_moves(&moves, &protected, |name| {
            reads += 1;
            assert_eq!(name, "main", "{case}");
            current.map(|oid| oid.cloned()).map_err(Clone::clone)
        }, |cur, new| {
            bases += 1;
            assert_eq!((cur, new), (&a, &b), "{case}");
            base.map(|oid| oid.cloned()).map_err(Clone::clone)
        });
        assert_eq!((reads, bases), calls, "{case}");
        let got = match &result {
            Ok(()) => Ok(()),
            Err(OplogError::Git(e)) => Err(Git(e)),
            Err(OplogError::Protected { refname, current, new, by }) => {
                assert_eq!((refname.as_str(), by.as_str()), ("main", "origin"), "{case}");
                Err(Protected(current.as_ref(), new))
            }
            Err(e) => panic!("{case}: {e:?}"),
        };
        assert_eq!(got, expected, "{case}");
    }
}
