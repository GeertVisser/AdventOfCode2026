use std::io;
use common::{count_occurrences, log_counts_desc, parse_values};

fn main() -> io::Result<()> {
    let ids: Vec<u32> = parse_values("Day 1 - Dusty Shed/PuzzleInput.txt")?;
    let counts = count_occurrences(&ids);
    log_counts_desc(&counts)?;
    Ok(())
}