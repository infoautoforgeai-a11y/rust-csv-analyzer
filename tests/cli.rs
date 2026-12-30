use std::{fs, process::Command};
#[test] fn reports_csv_shape() {
 let path = std::env::temp_dir().join(format!("analyzer-{}.csv", std::process::id()));
 fs::write(&path, "name,score\nAda,10\nLinus,20\n").unwrap();
 let out = Command::new(env!("CARGO_BIN_EXE_rust-csv-analyzer")).arg(&path).output().unwrap();
 let _ = fs::remove_file(path);
 assert!(out.status.success());
 let stdout = String::from_utf8_lossy(&out.stdout);
 assert!(stdout.contains("rows: 2"));
 assert!(stdout.contains("columns: 2"));
}
