use std::io;
use common::{count_occurrences, log_counts_desc, log_kv, parse_values, sort_counts_desc};

fn main() -> io::Result<()> {
    let ids: Vec<u32> = parse_values("Day 1 - Dusty Shed/PuzzleInput.txt")?;

    let counts = count_occurrences(&ids);
    log_counts_desc(&counts)?;

    let product: u64 = sort_counts_desc(&counts)
        .into_iter()
        .rev()
        .take(3)
        .map(|(id, _)| id as u64)
        .product();

    log_kv("resultaat", product)?;

    Ok(())
}