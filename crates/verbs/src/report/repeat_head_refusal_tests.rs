// codechi:test zit
use super::repeat_head_refusal;
use crate::report::{ExitCode, Holder, Report};

#[test]
fn repeat_head_refusal_is_the_head_refusal_whose_next_is_the_checkout_and_a_repeat() {
    let rows = [
        (Holder::Request, "check out the request's branch in the folder, then repeat the same command"),
        (Holder::Checkout, "check out the checkout's branch in the folder, then repeat the same command"),
    ];
    for (holder, next) in rows {
        assert_eq!(
            repeat_head_refusal(
                "snapshot",
                vec!["HEAD of the folder /w/a names no branch".to_string(), "output: this request".to_string()],
                holder,
            ),
            Report {
                verb: "snapshot".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec!["HEAD of the folder /w/a names no branch".to_string(), "output: this request".to_string()],
                owner: Some("the folder's HEAD".to_string()),
                next: next.to_string(),
                fields: vec![],
            },
            "{holder:?}"
        );
    }
}
