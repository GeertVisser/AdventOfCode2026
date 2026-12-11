#[derive(Copy, Clone, PartialEq)]
enum Position {
    Up = 0,
    Right = 1,
    Down = 2,
    Left = 3,
}

#[derive(Copy, Clone, PartialEq)]
struct Coord {
    row: usize,
    col: usize,
}

impl Coord {
    /// Geeft alle 4 buren terug met hun richting (None als ze buiten het grid vallen).
    fn neighbors(&self, height: usize, width: usize) -> [(Position, Option<Coord>); 4] {
        [
            (Position::Up, self.row.checked_sub(1).map(|row| Coord { row, col: self.col })),
            (Position::Right, (self.col + 1 < width).then(|| Coord { row: self.row, col: self.col + 1 })),
            (Position::Down, (self.row + 1 < height).then(|| Coord { row: self.row + 1, col: self.col })),
            (Position::Left, self.col.checked_sub(1).map(|col| Coord { row: self.row, col })),
        ]
    }
}




struct Grid {
    cells: Vec<Vec<char>>,
}

impl Grid {
    fn height(&self) -> usize {
        self.cells.len()
    }

    fn width(&self) -> usize {
        self.cells[0].len()
    }

    fn tile_at(&self, coord: Coord) -> char {
        self.cells[coord.row][coord.col]
    }

    /// Bekijkt één buurrichting vanaf `coord` en bepaalt of daar een verbinding moet, mag niet, of nog onbekend is.
    fn check_direction(&self, coord: Coord, neighbor: Option<Coord>) -> ConnectionStatus {
        match neighbor {
            None => ConnectionStatus::Forbidden,
            Some(neighbor_coord) => {
                let neighbor_tile = self.tile_at(neighbor_coord);
                // ... jouw check op '#', '.', of een bestaande trace
                todo!()
            }
        }
    }

    /// Probeert één vakje op `coord` op te lossen en in te vullen.
    fn resolve_cell(&mut self, coord: Coord) -> bool {
        if self.tile_at(coord) != '.' {
            return false;
        }

        let mut statuses = [ConnectionStatus::Unknown; 4];
        for (position, neighbor_coord) in coord.neighbors(self.height(), self.width()) {
            statuses[position as usize] = self.check_direction(coord, neighbor_coord);
        }

        // ... tel Moet / MagNiet en vul self.cells[coord.row][coord.col] in als hij vastligt
        todo!()
    }
}