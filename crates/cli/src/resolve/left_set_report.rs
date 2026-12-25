use ::join::LeftPartner;
use wuji_types::write_json_string;

use crate::json::write_json_strings;
use crate::report::{OutValue, Report};

pub(crate) fn left_set_report(report: Report, partners: &[LeftPartner]) -> Report {
    let mut lines = report.lines;
    lines.push(
        "the request has left its set's merge: it stands on the zone tip without its partners; its unit tests run \
         without them, and the set's tests run it with them after ccwuji join"
            .to_string(),
    );
    let mut objects = Vec::new();
    for partner in partners {
        let files: Vec<String> = partner.files.iter().map(|file| file.display().to_string()).collect();
        lines.push(format!("partner {} left: {}", partner.zone, files.join(", ")));
        let mut object = String::from("{\"zone\":");
        write_json_string(&mut object, &partner.zone);
        object.push_str(",\"files\":");
        write_json_strings(&mut object, &files);
        object.push('}');
        objects.push(object);
    }
    let mut fields = report.fields;
    fields.push(("left_partners".to_string(), OutValue::Raw(objects)));
    Report { lines, fields, next: "ccwuji join".to_string(), ..report }
}
