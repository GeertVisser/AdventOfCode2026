#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Square {
    pub row: usize,
    pub col: usize,
    pub size: usize, // dimensie: 1, 2, 3, ...
}

impl Square {
    /// Geeft de 4 hoekpunten terug vanaf (row, col) met stapgrootte `size`.
    pub fn corners(&self) -> [(usize, usize); 4] {
        [
            (self.row, self.col),                         // linksboven [0, 0]
            (self.row, self.col + self.size),             // rechtsboven [0, d]
            (self.row + self.size, self.col),             // linksonder [d, 0]
            (self.row + self.size, self.col + self.size), // rechtsonder [d, d]
        ]
    }

    pub fn area(&self) -> usize {
        self.size * self.size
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

    /// Controleert of alle 4 hoekpunten van `sq` binnen de matrix liggen en gelijk zijn aan `target`.
    pub fn is_valid_square(&self, sq: Square, target: char) -> bool {
        if sq.row + sq.size >= self.rows || sq.col + sq.size >= self.cols {
            return false;
        }

        sq.corners()
            .into_iter()
            .all(|(r, c)| self.cells[r][c] == target)
    }

    /// Zoekt alle vierkanten waarvan de 4 hoekpunten het karakter `target` bevatten.
    pub fn find_all_squares(&self, target: char) -> Vec<Square> {
        let mut found = Vec::new();

        for r in 0..self.rows {
            for c in 0..self.cols {
                if self.cells[r][c] != target {
                    continue;
                }

                let max_size_here = (self.rows - 1 - r).min(self.cols - 1 - c);

                for size in 1..=max_size_here {
                    let sq = Square { row: r, col: c, size };
                    if self.is_valid_square(sq, target) {
                        found.push(sq);
                    }
                }
            }
        }

        found
    }
}