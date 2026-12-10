use common::{log_kv, read_trimmed};
use day06::{LightGrid, parse_graph};
use std::io;

fn main() -> io::Result<()> {
    let example = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    let ex_grid = LightGrid::from_graph(&parse_graph(example));
    println!("{ex_grid}");
    assert_eq!(ex_grid.center(), 6);

    let program = read_trimmed("Day 6 - Obscured Airfield/PuzzleInput.txt")?;
    let grid = LightGrid::from_graph(&parse_graph(&program));

    // Tip: als je echte input groot is (bijv. 51x51), zet deze print gerust even uit of aan naar wens:
    println!("{grid}");

    log_kv("Part 1 resultaat (midden)", grid.center())
}