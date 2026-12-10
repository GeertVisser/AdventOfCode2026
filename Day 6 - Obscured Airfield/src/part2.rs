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
    let ex_anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
    assert_eq!(ex_grid.map_to_field(ex_anchors, 7), (12, 22));

    let program = read_trimmed("Day 6 - Obscured Airfield/PuzzleInput.txt")?;
    let grid = LightGrid::from_graph(&parse_graph(&program));

    let anchors = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let (x, y) = grid.map_to_field(anchors, 2026);

    log_kv("Part 2 resultaat", format!("{x},{y}"))
}