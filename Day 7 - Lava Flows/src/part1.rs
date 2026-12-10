use common::{log_kv, read_trimmed};
use day07::{Coord, parse_rules, resolve_target};
use std::io;

fn main() -> io::Result<()> {
    let example = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    let ex_rules = parse_rules(example);
    assert_eq!(
        resolve_target("SHOVEL", &ex_rules),
        Coord { x: 10185, y: 13797 }
    );

    let program = read_trimmed("Day 7 - Lava Flows/PuzzleInput.txt")?;
    let rules = parse_rules(&program);
    let shovel = resolve_target("SHOVEL", &rules);

    log_kv("Part 1 resultaat (SHOVEL)", format!("{},{}", shovel.x, shovel.y))
}