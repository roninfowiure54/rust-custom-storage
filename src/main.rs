use std::fs::OpenOptions;
use std::io::Write;

struct WriteAheadLog {
    file_path: String,
}

impl WriteAheadLog {
    fn new(path: &str) -> Self {
        Self { file_path: path.to_string() }
    }
    fn log_append(&self, key: &str, value: &str) {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file_path)
            .unwrap();
        writeln!(file, "SET {} = {}", key, value).unwrap();
    }
}

fn main() {
    let wal = WriteAheadLog::new("wal.log");
    wal.log_append("name", "ashley");
    println!("Appended SET command to Write-Ahead Log: wal.log");
}
