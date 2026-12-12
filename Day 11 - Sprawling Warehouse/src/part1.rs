use common::{log_kv, read_trimmed};
use day11::Program;
use std::path::Path;

fn main() {
    let input_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("PuzzleInput.txt");
    let raw = read_trimmed(&input_path)
        .unwrap_or_else(|e| panic!("Kon {:?} niet lezen: {}", input_path, e));

    let program = Program::parse(&raw).expect("Fout bij parsen van programma");
    log_kv("Aantal instructies", program.instructions.len()).unwrap();

    let regs = program.run_with_acc(2026);
    let final_acc = regs.get("acc").copied().unwrap_or(0);
    log_kv("Location ID voor item 2026 (Part 1)", final_acc).unwrap();
    log_kv("Eindwaarde acc (Part 1)", final_acc).unwrap();
}