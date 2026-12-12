use common::{log_kv, read_trimmed};
use day10::Region;
use std::path::Path;

fn main() {
    let input_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("PuzzleInput.txt");
    let raw = read_trimmed(&input_path)
        .unwrap_or_else(|e| panic!("Kon {:?} niet lezen: {}", input_path, e));

    let regions = Region::parse_all(&raw);
    log_kv("Aantal regio's", regions.len()).expect("Kon niet naar stdout schrijven");

    let mut product_total: usize = 1;

    for (idx, region) in regions.iter().enumerate() {
        let solution = region
            .solve_part2(true)
            .unwrap_or_else(|| panic!("Geen synchrone oplossing gevonden voor regio {}", idx + 1));

        let instr_preview: Vec<&str> = solution
            .instructions
            .iter()
            .map(|d| d.label())
            .collect();

        println!(
            "Regio {}: {} synchrone instructies ({} robots)",
            idx + 1,
            solution.steps,
            solution.states[0].len()
        );
        println!("  Instructies: {:?}\n", instr_preview);

        product_total *= solution.steps;

        let svg_path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join(format!("region_{}_part2.svg", idx + 1));
        region
            .save_svg_part2(&solution, svg_path.to_str().unwrap(), 20)
            .expect("Kon SVG niet opslaan");
    }

    log_kv("Eindantwoord Part 2 (product van alle regio's)", product_total)
        .expect("Kon niet naar stdout schrijven");
}