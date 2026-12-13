use common::{SvgCell, SvgGrid, log_kv, read_trimmed};
use day12::grid::is_wall;
use day12::parser::parse_schematic;
use day12::solver::{find_shortest_path_depth1, solve_shortest_crossing};
use std::collections::HashMap;
use std::path::Path;

fn main() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let input_path = manifest_dir.join("PuzzleInput.txt");
    let raw = read_trimmed(&input_path)
        .unwrap_or_else(|e| panic!("Kon {:?} niet lezen: {}", input_path, e));

    let rooms = parse_schematic(&raw).expect("Fout bij parsen van schematic");
    log_kv("Aantal ingeladen kamertypes", rooms.len()).unwrap();

    let steps = solve_shortest_crossing(&rooms, 'T', 8)
        .expect("Fout bij berekenen kortste route");
    log_kv("Minimum aantal stappen na 8 expansies (Part 1)", steps).unwrap();

    // Bouw SVG van diepte 1 (361x361) met SvgGrid uit common
    let path_d1 = find_shortest_path_depth1(&rooms, 'T')
        .expect("Fout bij vinden pad op diepte 1");

    let k = rooms[&'T'].size;
    let total = k * k;
    let cell_px = if total <= 50 { 16 } else { 6 };
    let mut svg = SvgGrid::new(total, total, cell_px).with_subgrid(k);

    // Map elk pad-vakje naar zijn index zodat we buren kunnen verbinden met lijnen
    let path_index: HashMap<(usize, usize), usize> = path_d1
        .iter()
        .enumerate()
        .map(|(i, &pos)| (pos, i))
        .collect();

    for r in 0..total {
        for c in 0..total {
            if let Some(&idx) = path_index.get(&(r, c)) {
                let is_adj = |nr: usize, nc: usize| {
                    path_index
                        .get(&(nr, nc))
                        .is_some_and(|&n_idx| idx.abs_diff(n_idx) == 1)
                };

                let mut cell = SvgCell {
                    fill: Some("#313244"),
                    fill_opacity: 1.0,
                    connections: [
                        r > 0 && is_adj(r - 1, c),          // 0: Up
                        c + 1 < total && is_adj(r, c + 1),  // 1: Right
                        r + 1 < total && is_adj(r + 1, c),  // 2: Down
                        c > 0 && is_adj(r, c - 1),          // 3: Left
                    ],
                    stroke: None,
                };

                // Markeer start (blauw) en finish (rood) extra duidelijk
                if idx == 0 {
                    cell = cell.with_fill("#89b4fa", 1.0);
                } else if idx + 1 == path_d1.len() {
                    cell = cell.with_fill("#f38ba8", 1.0);
                }

                svg.set(r, c, cell);
            } else if !is_wall(&rooms, 'T', 1, r, c).unwrap() {
                // Vloer iets lichter dan de donkere achtergrond (#1e1e2e = muur)
                svg.set(r, c, SvgCell::filled("#313244", 1.0));
            }
        }
    }

    let svg_path = manifest_dir.join("workshop_depth1.svg");
    svg.save_to_file(&svg_path)
        .expect("Fout bij opslaan SVG");

    println!(
        "SVG opgeslagen naar {:?} (padlengte op diepte 1: {} stappen)",
        svg_path,
        path_d1.len().saturating_sub(1)
    );
}