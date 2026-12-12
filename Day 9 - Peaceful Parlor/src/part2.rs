use common::{log_kv, read_trimmed};
use day09::Grid;
use std::io;

fn main() -> io::Result<()> {
    let input = read_trimmed("Day 9 - Peaceful Parlor/PuzzleInput.txt")?;
    let mut grid = Grid::parse(&input);

    grid.deduce();
    let islands = grid.damaged_islands();
    log_kv("Aantal losse eilandjes na Part 1", islands.len())?;

    let solved = grid.solve_part2();

    log_kv("Opgelost", solved)?;
    log_kv("Nog onbekend", grid.remaining_damaged())?;
    log_kv("Total Print time (Part 2)", grid.total_print_time())?;

    grid.save_svg("Day 9 - Peaceful Parlor/grid_part2.svg", 12)?;

    Ok(())
}