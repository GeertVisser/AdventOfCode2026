use std::path::Path;
use common::{log_kv, read_trimmed};
use day11::Region;

fn main() {
    let input_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("PuzzleInput.txt");
    let raw = read_trimmed(&input_path)
        .unwrap_or_else(|e| panic!("Kon {:?} niet lezen: {}", input_path, e));

    let regions = Region::parse_all(&raw);
    log_kv("Aantal regio's", regions.len()).expect("Kon niet naar stdout schrijven");

    let mut product_total: usize = 1;

    for (idx, region) in regions.iter().enumerate() {
        let analysis = region.analyze();
        analysis.print_summary(idx);

        let region_steps = analysis.total_steps_part1();
        println!("  -> Totaal stappen regio {}: {}\n", idx + 1, region_steps);

        product_total *= region_steps;

        let svg_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("region_{}_part1.svg", idx + 1));
        region
            .save_svg(&analysis, svg_path.to_str().unwrap(), 20)
            .expect("Kon SVG niet opslaan");
    }

    log_kv("Eindantwoord (product van alle regio's)", product_total)
        .expect("Kon niet naar stdout schrijven");
}