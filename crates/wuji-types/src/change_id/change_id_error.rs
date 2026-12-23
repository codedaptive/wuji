#[derive(Debug)]
pub enum ChangeIdError {
    Malformed { text: String, reason: String },
    Random { source: std::io::Error },
}
