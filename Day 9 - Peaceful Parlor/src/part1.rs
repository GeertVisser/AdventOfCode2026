use common::{log_kv, read_trimmed};
use day09::Grid;
use std::io;

fn main() -> io::Result<()> {
    let input = read_trimmed("Day 9 - Peaceful Parlor/PuzzleInput.txt")?;
    let mut grid = Grid::parse(&input);

    log_kv("Grid grootte", format!("{}x{}", grid.width(), grid.height()))?;
    log_kv("Beschadigde tegels vooraf", grid.remaining_damaged())?;

    let resolved = grid.deduce();

    log_kv("Opgeloste tegels", resolved)?;
    log_kv("Nog onbekend", grid.remaining_damaged())?;

    println!("\n{grid}");

    Ok(())
}