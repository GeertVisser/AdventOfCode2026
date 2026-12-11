use common::{log_kv, read_trimmed};
use day09::{parse_input, solve_with_log};
use std::io;

fn main() -> io::Result<()> {
 
    let program = read_trimmed("Day 9 - Peaceful Parlor/PuzzleInput.txt")?;

    let input = parse_input(&program);

    log_kv("Seed", input.seed)?;
    log_kv("Password start", input.password_start)?;
    log_kv("Password length", input.password_length)?;

    let result = solve_with_log(&input, true);

    log_kv("Part 1 resultaat", result)
}