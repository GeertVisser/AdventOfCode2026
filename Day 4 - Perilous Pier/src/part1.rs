use common::{log_kv, read_trimmed};
use day03::Grid;
use std::io;

const TARGET_CHAR: char = '#';

fn solve(input: &str) -> usize {
    let grid = Grid::from_input(input);
    let squares = grid.find_aligned_squares(TARGET_CHAR);
    squares.len()
}

fn main() -> io::Result<()> {
    // Tip: plak hier eventueel het voorbeeld uit de puzzeltekst om te testen:
    // let test_input = read_trimmed("Day 3 - Foggy Forest/TestInput.txt")?;
    // assert_eq!(solve(&test_input), 0);

    let program = read_trimmed("Day 4 - Perilous Pier/PuzzleInput.txt")?;
    let answer = solve(&program);

    log_kv("Part 1 resultaat", answer)
}