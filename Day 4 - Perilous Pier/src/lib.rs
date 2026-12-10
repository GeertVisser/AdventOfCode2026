#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Square {
    pub row: usize,
    pub col: usize,
    pub dr: usize, // verticale verplaatsing van de eerste zijde (>= 0)
    pub dc: usize, // horizontale verplaatsing van de eerste zijde (> 0)
}

impl Square {
    /// Geeft de 4 hoekpunten terug (als `isize` omdat `col - dr` negatief kan uitvallen).
    pub fn corners(&self) -> [(isize, isize); 4] {
        let r = self.row as isize;
        let c = self.col as isize;
        let dr = self.dr as isize;
        let dc = self.dc as isize;

        [
            (r, c),                   // Hoek 1 (top / linksboven)
            (r + dr, c + dc),         // Hoek 2 (rechts)
            (r + dc, c - dr),         // Hoek 3 (links)
            (r + dr + dc, c + dc - dr), // Hoek 4 (onder)
        ]
    }
}

pub struct Grid {
    cells: Vec<Vec<char>>,
    pub rows: usize,
    pub cols: usize,
}

impl Grid {
    pub fn from_input(input: &str) -> Self {
        let cells: Vec<Vec<char>> = input
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(|line| line.chars().collect())
            .collect();

        let rows = cells.len();
        let cols = cells.first().map_or(0, Vec::len);
        Self { cells, rows, cols }
    }

    fn is_target(&self, r: isize, c: isize, target: char) -> bool {
        if r < 0 || c < 0 {
            return false;
        }
        let (r, c) = (r as usize, c as usize);
        r < self.rows && c < self.cols && self.cells[r][c] == target
    }

    pub fn is_valid_square(&self, sq: Square, target: char) -> bool {
        sq.corners()
            .into_iter()
            .all(|(r, c)| self.is_target(r, c, target))
    }

    /// Part 1: alleen rechte vierkanten (dr = 0, dc = size).
    pub fn find_aligned_squares(&self, target: char) -> Vec<Square> {
        let mut found = Vec::new();

        for r in 0..self.rows {
            for c in 0..self.cols {
                if self.cells[r][c] != target {
                    continue;
                }
                let max_size = (self.rows - 1 - r).min(self.cols - 1 - c);
                for size in 1..=max_size {
                    let sq = Square { row: r, col: c, dr: 0, dc: size };
                    if self.is_valid_square(sq, target) {
                        found.push(sq);
                    }
                }
            }
        }

        found
    }

    /// Part 2: alle vierkanten onder elke mogelijke rotatie (dr >= 0, dc > 0).
    pub fn find_all_rotated_squares(&self, target: char) -> Vec<Square> {
        let mut found = Vec::new();

        for r in 0..self.rows {
            for c in 0..self.cols {
                if self.cells[r][c] != target {
                    continue;
                }

                // r + dr + dc < rows  =>  dr + dc <= rows - 1 - r
                let max_span = self.rows - 1 - r;

                for dr in 0..=max_span {
                    // c - dr >= 0  =>  dr <= c
                    if dr > c {
                        break;
                    }
                    for dc in 1..=(max_span - dr) {
                        // c + dc < cols
                        if c + dc >= self.cols {
                            break;
                        }
                        let sq = Square { row: r, col: c, dr, dc };
                        if self.is_valid_square(sq, target) {
                            found.push(sq);
                        }
                    }
                }
            }
        }

        found
    }
}