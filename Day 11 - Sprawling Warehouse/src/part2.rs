use common::{log_kv, read_trimmed};
use day11::engine::{count_initial_acc_values, find_initial_acc_intervals};
use day11::parser::Program;
use std::path::Path;

fn main() {
    let input_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("PuzzleInput.txt");
    let raw = read_trimmed(&input_path)
        .unwrap_or_else(|e| panic!("Kon {:?} niet lezen: {}", input_path, e));

    let program = Program::parse(&raw).expect("Fout bij parsen van programma");
    let intervals = find_initial_acc_intervals(&program, 2026)
        .expect("Fout bij interval-analyse");
    let total_count = count_initial_acc_values(&program, 2026).unwrap();

    log_kv("Aantal intervallen", intervals.len()).unwrap();
    log_kv("Aantal locatie-ID's met item 2026 (Part 2)", total_count).unwrap();
}