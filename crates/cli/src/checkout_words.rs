use verbs::report::Report;

const WORDS: [(&str, &str); 2] =
    [("this request", "this checkout"), ("the request's branch", "the checkout's branch")];

pub(crate) fn checkout_words(report: Report) -> Report {
    let reworded = |text: String| WORDS.iter().fold(text, |text, (request, checkout)| text.replace(request, checkout));
    Report { owner: report.owner.map(reworded), next: reworded(report.next), ..report }
}
