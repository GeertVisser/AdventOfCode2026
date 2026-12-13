use common::{log_kv, read_trimmed};
use day12::grid::render_map;
use day12::parser::parse_schematic;
use std::path::Path;

fn main() {
    let input_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("PuzzleInput.txt");
    let raw = read_trimmed(&input_path)
        .unwrap_or_else(|e| panic!("Kon {:?} niet lezen: {}", input_path, e));

    let rooms = parse_schematic(&raw).expect("Fout bij parsen van schematic");
    log_kv("Aantal ingeladen kamertypes", rooms.len()).unwrap();

    // Render diepte 1 (25x25) voor hoofdkamer 'T' als visuele check
    let map_d1 = render_map(&rooms, 'T', 1).expect("Fout bij renderen van diepte 1");
    println!("\n--- Kaart op diepte 1 (25x25) ---\n{}", map_d1);
}