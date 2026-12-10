use std::io;
use common::{log_kv, read_trimmed};

fn color_index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        other => panic!("Onbekende kleur: {other}"),
    }
}

fn calculate_distance(program: &str) -> u64 {
    let mut current = 0; // Start op 'r' (index 0)
    let mut total_distance: u64 = 0;

    for ch in program.chars() {
        let next = color_index(ch);
        let diff = (next + 6 - current) % 6;
        let step = if diff == 0 { 6 } else { diff };

        total_distance += step as u64;
        current = next;
    }

    total_distance
}

fn main() -> io::Result<()> {
    // Test eerst de voorbeelden uit de puzzelbeschrijving
    assert_eq!(calculate_distance("obbvb"), 16);
    assert_eq!(calculate_distance("roygbv"), 11);
    assert_eq!(calculate_distance("vbgyor"), 30);
    assert_eq!(calculate_distance("vvvvvv"), 35);

    let program = read_trimmed("Day 2 - Fulminating Farmland/PuzzleInput.txt")?;
    let answer = calculate_distance(&program);

    log_kv("Totale afstand", answer)?;

    Ok(())
}