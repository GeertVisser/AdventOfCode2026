use common::{log_kv, read_trimmed};
use day05::sum_all_reachable_4_digits;
use std::io;

fn main() -> io::Result<()> {
    let example = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(sum_all_reachable_4_digits(example), 35332647);

    let program = read_trimmed("Day 5 - Rhythmic Factory/PuzzleInput.txt")?;
    let answer = sum_all_reachable_4_digits(&program);

    log_kv("Part 2 resultaat", answer)
}