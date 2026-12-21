pub struct Configuration {
    pub log_file: String,
}

impl Configuration {
    pub fn new() -> Self {
        Self { log_file: "/tmp/code.log".to_string() }
    }
}