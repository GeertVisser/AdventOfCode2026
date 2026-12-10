use common::{log_kv, read_trimmed};
use day05::sum_reachable;
use std::io;

fn main() -> io::Result<()> {
    let example = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(sum_reachable(example, 3), 4268);

    let program = read_trimmed("Day 5 - Rhythmic Factory/PuzzleInput.txt")?;
    let answer = sum_reachable(&program, 3);

    log_kv("Part 1 resultaat", answer)
}