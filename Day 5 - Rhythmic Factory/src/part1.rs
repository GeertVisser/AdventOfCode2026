use common::{log_kv, read_trimmed};
use day04::total_min_instructions;
use std::io;

fn main() -> io::Result<()> {
    let example = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    assert_eq!(total_min_instructions(example), 16);

    let program = read_trimmed("Day 5 - Rhythmic Factory/PuzzleInput.txt")?;
    let answer = total_min_instructions(&program);

    log_kv("Part 1 resultaat", answer)
}