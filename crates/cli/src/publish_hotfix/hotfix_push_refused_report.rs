use gitio::{Oid, PushRefusal};
use land::LandRefs;

use crate::landing::push_refusal_words;
use crate::report::{ExitCode, OutValue, Report};

pub(crate) fn hotfix_push_refused_report(
    refs: &LandRefs,
    refname: &str,
    refusal: &PushRefusal,
    hotfix: &Oid,
) -> Report {
    let remote = &refs.remote;
    let words = match refusal {
        PushRefusal::Other(text) => text.clone(),
        _ => push_refusal_words(refusal),
    };
    Report {
        verb: "publish-hotfix".to_string(),
        exit: ExitCode::Refused,
        outcome: "push-refused".to_string(),
        lines: vec![format!("{remote} refused {refname}: {words}")],
        owner: Some(format!("the remote {remote}")),
        next: format!("clear what {remote} refused ({words}), then ccwuji publish-hotfix {hotfix} --actor <name>"),
        fields: vec![
            ("refname".to_string(), OutValue::Text(refname.to_string())),
            ("refusal".to_string(), OutValue::Text(words)),
            ("pushed".to_string(), OutValue::Bool(false)),
        ],
    }
}
