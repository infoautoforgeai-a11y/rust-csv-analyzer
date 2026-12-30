# rust-csv-analyzer

Inspect a CSV file and print its data-row count, column count, header names, and maximum observed field width per column.

## Run

```sh
cargo run -- data.csv
cargo test
```

The first row is treated as the header. Records are parsed with the Rust `csv` crate, so quoted fields and embedded delimiters are handled correctly. The tool reads input only and never changes the source file.

## License

MIT.
