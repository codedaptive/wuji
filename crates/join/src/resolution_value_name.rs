//! RESOLUTION_VALUE: the one place the prefix lives of the value names under which a resolve's final op records the
//! store keys its join wrote. No unit test of its own: a declaration only; encode_resolution_value_tests and
//! decode_resolution_value_tests exercise it.

/// A resolve op's value name for one store key is this prefix followed by the key: `resolution <key>`.
pub(crate) const RESOLUTION_VALUE: &str = "resolution ";
