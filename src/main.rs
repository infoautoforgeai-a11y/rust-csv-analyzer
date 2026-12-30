use std::{env, process};
fn run(path: &str) -> Result<(), Box<dyn std::error::Error>> {
 let mut rdr = csv::Reader::from_path(path)?;
 let headers = rdr.headers()?.clone();
 let mut rows = 0usize;
 let mut widths = vec![0usize; headers.len()];
 for (i, h) in headers.iter().enumerate() { widths[i] = h.len(); }
 for record in rdr.records() { let record = record?; rows += 1; for (i, field) in record.iter().enumerate() { if i < widths.len() { widths[i] = widths[i].max(field.len()); } } }
 println!("rows: {rows}\ncolumns: {}", headers.len());
 for (i, h) in headers.iter().enumerate() { println!("{} (max width: {})", h, widths[i]); }
 Ok(())
}
fn main() { let path = env::args().nth(1).unwrap_or_else(|| { eprintln!("usage: csv-analyzer <file.csv>"); process::exit(2); }); if let Err(e) = run(&path) { eprintln!("error: {e}"); process::exit(1); } }
