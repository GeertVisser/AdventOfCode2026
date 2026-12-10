use common::{log_kv, read_trimmed};
use day07::{parse_rules, resolve_target};
use std::io;

fn main() -> io::Result<()> {
    let program = read_trimmed("Day 7 - Lava Flows/PuzzleInput.txt")?; // gebruik hetzelfde pad als in part1.rs
    let rules = parse_rules(&program);
    let x_coord = resolve_target("X", &rules);

    log_kv("Part 2 resultaat (X)", format!("{},{}", x_coord.x, x_coord.y))
}