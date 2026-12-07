//! Reads the pid a formatter script wrote to its pid file.
use std::fs;

pub fn formatter_pid(path: &std::path::Path) -> u32 {
    fs::read_to_string(path).unwrap().trim().parse().unwrap()
}
