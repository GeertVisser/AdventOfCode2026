use common::{log_kv, read_trimmed};
use day02::step_distance;
use std::io;

fn calculate_distance(program: &str) -> u64 {
    let mut current = 'r';
    let mut total_distance: u64 = 0;

    for next in program.chars() {
        total_distance += step_distance(current, next) as u64;
        current = next;
    }

    total_distance
}

fn main() -> io::Result<()> {
    assert_eq!(calculate_distance("obbvb"), 16);
    assert_eq!(calculate_distance("roygbv"), 11);
    assert_eq!(calculate_distance("vbgyor"), 30);
    assert_eq!(calculate_distance("vvvvvv"), 35);

    let program = read_trimmed("Day 2 - Fulminating Farmland/PuzzleInput.txt")?;
    log_kv("Part 1 resultaat", calculate_distance(&program))
}