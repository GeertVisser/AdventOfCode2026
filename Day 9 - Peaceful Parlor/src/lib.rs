use common::{GridDirections, SvgCell, SvgGrid};
use std::fmt;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Position {
    Up = 0,
    Right = 1,
    Down = 2,
    Left = 3,
}

impl Position {
    pub const ALL: [Position; 4] = [
        Position::Up,
        Position::Right,
        Position::Down,
        Position::Left,
    ];

    pub const fn opposite(self) -> Position {
        match self {
            Position::Up => Position::Down,
            Position::Right => Position::Left,
            Position::Down => Position::Up,
            Position::Left => Position::Right,
        }
    }
}

impl GridDirections for Position {
    const UP: Self = Position::Up;
    const RIGHT: Self = Position::Right;
    const DOWN: Self = Position::Down;
    const LEFT: Self = Position::Left;

    fn to_index(self) -> usize {
        self as usize
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ConnectionStatus {
    Must,
    Forbidden,
    Unknown,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Tile {
    DamagedTrace,    // '.'
    Obstruction,     // '#'
    VerticalTrace,   // '|'
    HorizontalTrace, // '-'
    BelowRight,      // 'F'
    BelowLeft,       // '7'
    AboveRight,      // 'L'
    AboveLeft,       // 'J'
}

impl Tile {
    pub const fn base_print_time(self) -> usize {
        match self {
            Tile::DamagedTrace | Tile::Obstruction => 0,
            Tile::VerticalTrace => 2,
            Tile::HorizontalTrace => 3,
            Tile::BelowRight => 5,
            Tile::BelowLeft => 7,
            Tile::AboveRight => 11,
            Tile::AboveLeft => 13,
        }
    }
    
    pub fn from_char(c: char) -> Self {
        match c {
            '.' => Tile::DamagedTrace,
            '#' => Tile::Obstruction,
            '|' => Tile::VerticalTrace,
            '-' => Tile::HorizontalTrace,
            'F' => Tile::BelowRight,
            '7' => Tile::BelowLeft,
            'L' => Tile::AboveRight,
            'J' => Tile::AboveLeft,
            _ => panic!("Onbekend tegel-karakter: {c}"),
        }
    }

    pub const fn to_char(self) -> char {
        match self {
            Tile::DamagedTrace => '.',
            Tile::Obstruction => '#',
            Tile::VerticalTrace => '|',
            Tile::HorizontalTrace => '-',
            Tile::BelowRight => 'F',
            Tile::BelowLeft => '7',
            Tile::AboveRight => 'L',
            Tile::AboveLeft => 'J',
        }
    }

    /// Geeft terug of deze tegel in de gevraagde richting moet verbinden, niet mag verbinden, of onbekend is.
    pub const fn connects_to(self, direction: Position) -> ConnectionStatus {
        match self {
            Tile::DamagedTrace => ConnectionStatus::Unknown,
            Tile::Obstruction => ConnectionStatus::Forbidden,
            Tile::VerticalTrace => match direction {
                Position::Up | Position::Down => ConnectionStatus::Must,
                _ => ConnectionStatus::Forbidden,
            },
            Tile::HorizontalTrace => match direction {
                Position::Left | Position::Right => ConnectionStatus::Must,
                _ => ConnectionStatus::Forbidden,
            },
            Tile::BelowRight => match direction {
                Position::Down | Position::Right => ConnectionStatus::Must,
                _ => ConnectionStatus::Forbidden,
            },
            Tile::BelowLeft => match direction {
                Position::Down | Position::Left => ConnectionStatus::Must,
                _ => ConnectionStatus::Forbidden,
            },
            Tile::AboveRight => match direction {
                Position::Up | Position::Right => ConnectionStatus::Must,
                _ => ConnectionStatus::Forbidden,
            },
            Tile::AboveLeft => match direction {
                Position::Up | Position::Left => ConnectionStatus::Must,
                _ => ConnectionStatus::Forbidden,
            },
        }
    }

    pub fn from_statuses(statuses: [ConnectionStatus; 4]) -> Option<Tile> {
        let must_count = statuses
            .iter()
            .filter(|&&s| s == ConnectionStatus::Must)
            .count();
        let forbidden_count = statuses
            .iter()
            .filter(|&&s| s == ConnectionStatus::Forbidden)
            .count();

        let connections = if must_count == 2 {
            statuses.map(|s| s == ConnectionStatus::Must)
        } else if forbidden_count == 2 {
            statuses.map(|s| s != ConnectionStatus::Forbidden)
        } else {
            return None;
        };

        match connections {
            [true, false, true, false] => Some(Tile::VerticalTrace),
            [false, true, false, true] => Some(Tile::HorizontalTrace),
            [false, true, true, false] => Some(Tile::BelowRight),
            [false, false, true, true] => Some(Tile::BelowLeft),
            [true, true, false, false] => Some(Tile::AboveRight),
            [true, false, false, true] => Some(Tile::AboveLeft),
            _ => None,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Coord {
    pub row: usize,
    pub col: usize,
}

impl Coord {
    pub const fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }

    /// Geeft alle 4 buren terug met hun richting (None als ze buiten het grid vallen).
    pub fn neighbors(&self, height: usize, width: usize) -> [(Position, Option<Coord>); 4] {
        [
            (
                Position::Up,
                self.row
                    .checked_sub(1)
                    .map(|row| Coord::new(row, self.col)),
            ),
            (
                Position::Right,
                (self.col + 1 < width).then(|| Coord::new(self.row, self.col + 1)),
            ),
            (
                Position::Down,
                (self.row + 1 < height).then(|| Coord::new(self.row + 1, self.col)),
            ),
            (
                Position::Left,
                self.col
                    .checked_sub(1)
                    .map(|col| Coord::new(self.row, col)),
            ),
        ]
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    cells: Vec<Vec<Tile>>,
}

impl Grid {
    pub fn total_print_time(&self) -> usize {
        let mut total = 0;

        for (row, tiles) in self.cells.iter().enumerate() {
            for (col, &tile) in tiles.iter().enumerate() {
                let position_factor = 1 + row + (1000 * col);
                total += tile.base_print_time() * position_factor;
            }
        }

        total
    }

    pub fn parse(input: &str) -> Self {
        let cells = input
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| line.trim().chars().map(Tile::from_char).collect())
            .collect();

        Self { cells }
    }

    pub fn height(&self) -> usize {
        self.cells.len()
    }

    pub fn width(&self) -> usize {
        self.cells.first().map_or(0, Vec::len)
    }

    pub fn tile_at(&self, coord: Coord) -> Tile {
        self.cells[coord.row][coord.col]
    }

    fn set_tile(&mut self, coord: Coord, tile: Tile) {
        self.cells[coord.row][coord.col] = tile;
    }

    /// Bekijkt één buurrichting vanaf een vakje en vraagt hoe die buur naar ons kijkt.
    pub fn check_direction(&self, position: Position, neighbor: Option<Coord>) -> ConnectionStatus {
        neighbor.map_or(ConnectionStatus::Forbidden, |neighbor_coord| {
            self.tile_at(neighbor_coord)
                .connects_to(position.opposite())
        })
    }

    /// Probeert één vakje op `coord` op te lossen en in te vullen. Geeft `true` terug bij wijziging.
    pub fn resolve_cell(&mut self, coord: Coord) -> bool {
        if self.tile_at(coord) != Tile::DamagedTrace {
            return false;
        }

        let mut statuses = [ConnectionStatus::Unknown; 4];
        for (position, neighbor_coord) in coord.neighbors(self.height(), self.width()) {
            statuses[position as usize] = self.check_direction(position, neighbor_coord);
        }

        if let Some(resolved_tile) = Tile::from_statuses(statuses) {
            self.set_tile(coord, resolved_tile);
            true
        } else {
            false
        }
    }

    /// Herhaalt `resolve_cell` over het hele bord totdat er geen vakjes meer veranderen.
    /// Geeft `(aantal_opgeloste_tegels, aantal_passes)` terug.
    pub fn deduce(&mut self) -> (usize, usize) {
        let mut total_resolved = 0;
        let mut passes = 0;

        loop {
            passes += 1;
            let mut changed_in_pass = false;

            for row in 0..self.height() {
                for col in 0..self.width() {
                    if self.resolve_cell(Coord::new(row, col)) {
                        total_resolved += 1;
                        changed_in_pass = true;
                    }
                }
            }

            if !changed_in_pass {
                break;
            }
        }

        (total_resolved, passes)
    }

    pub fn remaining_damaged(&self) -> usize {
        self.cells
            .iter()
            .flatten()
            .filter(|&&tile| tile == Tile::DamagedTrace)
            .count()
    }

    pub fn save_svg(&self, path: &str, cell_size: usize) -> std::io::Result<()> {
        let mut svg = SvgGrid::new(self.width(), self.height(), cell_size);

        for row in 0..self.height() {
            for col in 0..self.width() {
                let cell = match self.tile_at(Coord::new(row, col)) {
                    Tile::Obstruction => SvgCell::filled("#45475a", 1.0),
                    Tile::DamagedTrace => SvgCell::filled("#f38ba8", 0.25),
                    tile => SvgCell::from_directions(|dir: Position| {
                        tile.connects_to(dir) == ConnectionStatus::Must
                    }),
                };
                svg.set(row, col, cell);
            }
        }

        svg.save_to_file(path)
    }
}

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (row_idx, row) in self.cells.iter().enumerate() {
            if row_idx > 0 {
                writeln!(f)?;
            }
            for tile in row {
                write!(f, "{}", tile.to_char())?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_examples() {
        // Voorbeeld 1
        let mut grid1 = Grid::parse(concat!(
            "...#..\n",
            "......\n",
            "F...F.\n",
            "L..7..\n",
            "......\n",
            "...#..\n",
        ));
        grid1.deduce();
        assert_eq!(grid1.total_print_time(), 290_521);

        // Voorbeeld 2 (tiny)
        let mut grid2 = Grid::parse("F-7\n|#|\nL-J\n");
        grid2.deduce();
        assert_eq!(grid2.total_print_time(), 50_104);

        // Voorbeeld 3 (groter met overgebleven '.')
        let mut grid3 = Grid::parse(concat!(
            "..........\n",
            ".|.F..|...\n",
            "..|....-..\n",
            "...L.F-..J\n",
            "L...#...-.\n",
            ".....-...|\n",
            "..7#L..|..\n",
            "|.........\n",
            "..||..-.-.\n",
            "..........\n",
        ));
        grid3.deduce();
        assert_eq!(grid3.total_print_time(), 1_853_455);
    }

    #[test]
    fn test_example_deduction() {
        let input = concat!(
            "...#..\n",
            "......\n",
            "F...F.\n",
            "L..7..\n",
            "......\n",
            "...#..\n",
        );

        let mut grid = Grid::parse(input);
        let (resolved, _passes) = grid.deduce();

        println!("Opgelost ({resolved} vakjes):\n{grid}");
        println!("Nog over: {}", grid.remaining_damaged());

        assert_eq!(grid.tile_at(Coord::new(0, 0)), Tile::BelowRight); // 'F'
        assert_eq!(grid.tile_at(Coord::new(0, 1)), Tile::HorizontalTrace); // '-'
        assert_eq!(grid.tile_at(Coord::new(0, 2)), Tile::BelowLeft); // '7'
        assert_eq!(grid.tile_at(Coord::new(0, 4)), Tile::BelowRight); // 'F'
        assert_eq!(grid.tile_at(Coord::new(0, 5)), Tile::BelowLeft); // '7'
    }
}