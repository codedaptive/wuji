use verbs::report::{ExitCode, OutValue, Report};
use wuji_types::{write_json_string, write_json_strings};

use super::plain_next_words;
use crate::savings::{answer_chars, write_saved_json};

pub fn render_json(report: &Report) -> String {
    let mut out = String::from("{\"verb\":");
    write_json_string(&mut out, &report.verb);
    out.push_str(&format!(",\"ok\":{},\"outcome\":", report.exit == ExitCode::Done));
    write_json_string(&mut out, &report.outcome);
    out.push_str(&format!(",\"exit\":{},\"next\":", report.exit as i32));
    write_json_string(&mut out, &plain_next_words(&report.next));
    out.push_str(",\"lines\":");
    match report.fields.iter().find(|(key, _)| key == "lines") {
        Some((_, value)) => write_value(&mut out, value, report),
        None => write_json_strings(
            &mut out,
            &report.lines.iter().map(|line| plain_next_words(line)).collect::<Vec<_>>(),
        ),
    }
    out.push_str(",\"owner\":");
    match &report.owner {
        Some(owner) => write_json_string(&mut out, owner),
        None => out.push_str("null"),
    }
    for (key, value) in report.fields.iter().filter(|(key, _)| key != "lines") {
        out.push(',');
        write_json_string(&mut out, key);
        out.push(':');
        write_value(&mut out, value, report);
    }
    out.push_str("}\n");
    out
}

fn write_value(out: &mut String, value: &OutValue, report: &Report) {
    match value {
        OutValue::Text(s) => write_json_string(out, s),
        OutValue::Number(n) => out.push_str(&n.to_string()),
        OutValue::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        OutValue::Null => out.push_str("null"),
        OutValue::Texts(items) => write_json_strings(out, items),
        OutValue::Raw(values) => {
            out.push('[');
            out.push_str(&values.join(","));
            out.push(']');
        }
        OutValue::List(values) => {
            out.push('[');
            for (index, member) in values.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_value(out, member, report);
            }
            out.push(']');
        }
        OutValue::Object(members) => {
            out.push('{');
            for (index, (name, member)) in members.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                write_json_string(out, name);
                out.push(':');
                write_value(out, member, report);
            }
            out.push('}');
        }
        OutValue::Saved(savings) => write_saved_json(out, savings, answer_chars(report)),
    }
}
