use common::{log_kv, read_trimmed};
use day03::Grid;
use std::io;

const TARGET_CHAR: char = '#';

fn solve(input: &str) -> usize {
    let grid = Grid::from_input(input);
    grid.find_all_rotated_squares(TARGET_CHAR).len()
}

fn main() -> io::Result<()> {
    // Test de 4 voorbeelden uit Part Two (elk bevat precies 1 vierkant)
    let ex1 = "\
#...#
.....
.....
.....
#...#";
    let ex2 = "\
.#...
....#
.....
#....
...#.";
    let ex3 = "\
..#..
.....
#...#
.....
..#..";
    let ex4 = "\
....#..
.......
#......
.......
......#
.......
..#....";

    assert_eq!(solve(ex1), 1);
    assert_eq!(solve(ex2), 1);
    assert_eq!(solve(ex3), 1);
    assert_eq!(solve(ex4), 1);

    let program = read_trimmed("Day 3 - Foggy Forest/PuzzleInput.txt")?;
    let answer = solve(&program);

    log_kv("Part 2 resultaat", answer)
}