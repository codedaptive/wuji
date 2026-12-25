use super::PushAnswer;

const WORDS: [(&str, &str); 2] =
    [("this request", "this checkout"), ("the zone coordinator", "whoever made this checkout")];

pub(crate) fn checkout_push_words(answer: PushAnswer) -> PushAnswer {
    if answer.outcome != "remote-diverged" {
        return answer;
    }
    let reworded = |text: String| WORDS.iter().fold(text, |text, (request, checkout)| text.replace(request, checkout));
    PushAnswer {
        lines: answer.lines.into_iter().map(reworded).collect(),
        owner: answer.owner.map(reworded),
        next: answer.next.map(reworded),
        ..answer
    }
}
