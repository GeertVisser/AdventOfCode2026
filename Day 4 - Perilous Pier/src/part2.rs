use common::{log_kv, read_trimmed};
use day04::min_instructions;
use std::io;

fn solve(input: &str) -> usize {
    let combined: String = input
        .lines()
        .map(str::trim)
        .collect();

    min_instructions(&combined)
}

fn main() -> io::Result<()> {
    let example = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    assert_eq!(solve(example), 29);

    let program = read_trimmed("Day 4 - Perilous Pier/PuzzleInput.txt")?;
    let answer = solve(&program);

    log_kv("Part 2 resultaat", answer)
}