macro_rules! record_then_take {
    (@owned $field:ident) => { $field.to_owned() };
    (@owned $field:ident $value:expr) => { $value };
    ($join:expr, $method:literal, $name:ident { $($field:ident $(: $value:expr)?),* $(,)? }) => {{
        $join.lock().calls.push($crate::JoinCall::$name {
            $($field: $crate::record_then_take::record_then_take!(@owned $field $($value)?)),*
        });
        $join.take($method, $crate::answer_picker::answer_picker!($name))
    }};
}

pub(crate) use record_then_take;
