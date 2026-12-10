use common::{log_kv, read_trimmed};
use day02::{COLORS, step_distance};
use std::io;

/// Geeft `(afstand, index_in_remaining)` terug, of `(0, 0)` als `target` niet meer beschikbaar is.
fn distance_if_available(remaining: &[char], current: char, target: char) -> (u32, usize) {
    match remaining.iter().position(|&c| c == target) {
        Some(idx) => (step_distance(current, target), idx),
        None => (0, 0),
    }
}

fn max_rearranged_distance(program: &str) -> u64 {
    let mut remaining: Vec<char> = program.chars().collect();
    let mut current = 'r';
    let mut total_distance: u64 = 0;

    while !remaining.is_empty() {
        let (best_dist, best_idx, best_color) = COLORS
            .into_iter()
            .map(|color| {
                let (dist, idx) = distance_if_available(&remaining, current, color);
                (dist, idx, color)
            })
            .max_by_key(|&(dist, _, _)| dist)
            .unwrap();

        remaining.swap_remove(best_idx);
        total_distance += best_dist as u64;
        current = best_color;
    }

    total_distance
}

fn main() -> io::Result<()> {
    assert_eq!(max_rearranged_distance("rybryb"), 32);
    assert_eq!(max_rearranged_distance("vrvbvg"), 33);
    assert_eq!(max_rearranged_distance("groovyyoyo"), 55);
    assert_eq!(max_rearranged_distance("roygbvroygbvroygbv"), 103);

    let program = read_trimmed("Day 2 - Fulminating Farmland/PuzzleInput.txt")?;
    log_kv("Part 2 resultaat", max_rearranged_distance(&program))
}