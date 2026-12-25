use crate::{
    decode_op_result, decode_op_values, decode_ref_move, object_fields, parse_json, take_string,
    JsonError, JsonValue, LineError, MarkedRecord, OpPhase, OpRecord, RefMove,
};

pub fn decode_marked_line(line: &str) -> Result<MarkedRecord, LineError> {
    let value = parse_json(line).map_err(|e| match e {
        JsonError::EndOfInput => LineError::Torn,
        JsonError::Invalid(reason) => LineError::Malformed(reason),
    })?;
    marked_record(value).map_err(LineError::Malformed)
}

fn marked_record(value: JsonValue) -> Result<MarkedRecord, String> {
    let keys = [
        "op_id", "key", "kind", "actor", "reason", "at", "phase", "moves", "result", "values", "remote",
    ];
    let [op_id, key, kind, actor, reason, at, phase, moves, result, values, remote] =
        object_fields(value, keys, "the record")?;
    let record = OpRecord {
        op_id: take_string(op_id, "op_id")?,
        key: take_string(key, "key")?,
        kind: take_string(kind, "kind")?,
        actor: take_string(actor, "actor")?,
        reason: take_string(reason, "reason")?,
        at: match at {
            Some(JsonValue::Number(n)) => n,
            Some(_) => return Err("at is not a non-negative integer".to_string()),
            None => return Err("missing key \"at\"".to_string()),
        },
        phase: phase_named(&take_string(phase, "phase")?)?,
        moves: match moves {
            Some(JsonValue::Array(items)) => ref_moves(items)?,
            Some(_) => return Err("moves is not an array".to_string()),
            None => return Err("missing key \"moves\"".to_string()),
        },
        result: result.map(decode_op_result).transpose()?,
    };
    let values = values.map(decode_op_values).transpose()?.unwrap_or_default();
    let remote = remote.map(|slot| take_string(Some(slot), "remote")).transpose()?;
    Ok(MarkedRecord {
        record,
        values,
        remote,
    })
}

fn phase_named(name: &str) -> Result<OpPhase, String> {
    match name {
        "intent" => Ok(OpPhase::Intent),
        "done" => Ok(OpPhase::Done),
        "failed" => Ok(OpPhase::Failed),
        other => Err(format!("unknown phase {other:?} (expected intent, done or failed)")),
    }
}

fn ref_moves(items: Vec<JsonValue>) -> Result<Vec<RefMove>, String> {
    items
        .into_iter()
        .enumerate()
        .map(|(i, item)| decode_ref_move(item).map_err(|e| format!("move {}: {e}", i + 1)))
        .collect()
}
