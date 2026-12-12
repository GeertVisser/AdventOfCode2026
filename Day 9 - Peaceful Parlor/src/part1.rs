use common::{log_kv, read_trimmed};
use day09::Grid;
use std::io;

fn main() -> io::Result<()> {
    let input = read_trimmed("Day 9 - Peaceful Parlor/PuzzleInput.txt")?;
    let mut grid = Grid::parse(&input);
    let damaged_before = grid.remaining_damaged();

    let (resolved, passes) = grid.deduce();

    println!("\n{grid}");

    log_kv("Grid grootte", format!("{}x{}", grid.width(), grid.height()))?;
    log_kv("Beschadigde tegels vooraf", damaged_before)?;

    log_kv("Aantal passes", passes)?;
    log_kv("Opgeloste tegels", resolved)?;
    log_kv("Nog onbekend", grid.remaining_damaged())?;

    log_kv("Total Print time", grid.total_print_time())?;

    grid.save_svg("Day 9 - Peaceful Parlor/grid.svg", 12)?;

    Ok(())
}