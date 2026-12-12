use common::{log_kv, read_trimmed};
use day11::engine::find_initial_acc_values;
use day11::parser::Program;
use std::path::Path;

fn main() {
    let input_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("PuzzleInput.txt");
    let raw = read_trimmed(&input_path)
        .unwrap_or_else(|e| panic!("Kon {:?} niet lezen: {}", input_path, e));

    let program = Program::parse(&raw).expect("Fout bij parsen van programma");
    let valid_ids = find_initial_acc_values(&program, 2026)
        .expect("Fout bij achterstevoren oplossen");

    log_kv("Aantal locatie-ID's met item 2026 (Part 2)", valid_ids.len()).unwrap();
    if let (Some(first), Some(last)) = (valid_ids.first(), valid_ids.last()) {
        println!("Bereik gevonden locatie-ID's: {} t/m {}", first, last);
    }
}