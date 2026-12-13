use common::{SvgCell, SvgGrid, log_kv, read_trimmed};
use day12::grid::is_wall;
use day12::parser::parse_schematic;
use day12::solver::{
    find_macro_path_top_two_levels, find_shortest_path_depth1, solve_shortest_crossing,
};
use std::collections::HashMap;
use std::path::Path;

fn render_path_svg<F>(
    total: usize,
    subgrid_step: usize,
    cell_px: usize,
    path: &[(usize, usize)],
    mut is_open_floor: F,
    output_path: &Path,
) where
    F: FnMut(usize, usize) -> bool,
{
    let mut svg = SvgGrid::new(total, total, cell_px).with_subgrid(subgrid_step);

    let path_index: HashMap<(usize, usize), usize> = path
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
                        r > 0 && is_adj(r - 1, c),         // 0: Up
                        c + 1 < total && is_adj(r, c + 1), // 1: Right
                        r + 1 < total && is_adj(r + 1, c), // 2: Down
                        c > 0 && is_adj(r, c - 1),         // 3: Left
                    ],
                    stroke: None,
                };

                if idx == 0 {
                    cell = cell.with_fill("#89b4fa", 1.0); // Start (blauw)
                } else if idx + 1 == path.len() {
                    cell = cell.with_fill("#f38ba8", 1.0); // Finish (rood)
                }

                svg.set(r, c, cell);
            } else if is_open_floor(r, c) {
                svg.set(r, c, SvgCell::filled("#313244", 1.0));
            }
        }
    }

    svg.save_to_file(output_path)
        .expect("Fout bij opslaan SVG");
}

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

    let k = rooms[&'T'].size;
    let total = k * k;
    let cell_px = if total <= 50 { 16 } else { 6 };

    // 1. Diepte 1: daadwerkelijke vloertegels en muren op het 361x361-grid
    let path_d1 = find_shortest_path_depth1(&rooms, 'T')
        .expect("Fout bij vinden pad op diepte 1");
    let svg_d1_path = manifest_dir.join("workshop_depth1.svg");
    render_path_svg(
        total,
        k,
        cell_px,
        &path_d1,
        |r, c| !is_wall(&rooms, 'T', 1, r, c).unwrap(),
        &svg_d1_path,
    );
    println!(
        "Diepte 1 SVG opgeslagen naar {:?} ({} stappen)",
        svg_d1_path,
        path_d1.len().saturating_sub(1)
    );

    // 2. Niveau 9 (8 expansies): macro-route over de bovenste twee niveaus (361x361 sub-kamers)
    let macro_path = find_macro_path_top_two_levels(&rooms, 'T', 8)
        .expect("Fout bij vinden macro-pad op niveau 9");
    let svg_macro_path = manifest_dir.join("workshop_level9_macro.svg");
    render_path_svg(
        total,
        k,
        cell_px,
        &macro_path,
        |_, _| false, // Elk vakje stelt een sub-kamer voor; alleen het pad wordt verlicht
        &svg_macro_path,
    );
    println!(
        "Niveau 9 macro-SVG opgeslagen naar {:?} ({} bezochte sub-kamers)",
        svg_macro_path,
        macro_path.len()
    );
}