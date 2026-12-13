use common::{log_kv, read_trimmed};
use day12::parser::parse_schematic;
use day12::solver::solve_shortest_crossing;
use std::path::Path;

fn main() {
    let input_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("PuzzleInput.txt");
    let raw = read_trimmed(&input_path)
        .unwrap_or_else(|e| panic!("Kon {:?} niet lezen: {}", input_path, e));

    let rooms = parse_schematic(&raw).expect("Fout bij parsen van schematic");
    log_kv("Aantal ingeladen kamertypes", rooms.len()).unwrap();

    let steps = solve_shortest_crossing(&rooms, 'T', 8)
        .expect("Fout bij berekenen kortste route");

    log_kv("Minimum aantal stappen na 8 expansies (Part 1)", steps).unwrap();
}