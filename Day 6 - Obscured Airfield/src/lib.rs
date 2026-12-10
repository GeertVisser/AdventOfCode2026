use std::collections::{HashMap, HashSet};
use std::fmt;

pub type Graph = HashMap<u32, HashSet<u32>>;

pub fn parse_graph(input: &str) -> Graph {
    let mut graph: Graph = HashMap::new();

    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (from_str, to_list) = line.split_once('-').expect("Ongeldige regel");
        let a: u32 = from_str.trim().parse().unwrap();

        for b_str in to_list.split(',') {
            let b: u32 = b_str.trim().parse().unwrap();
            graph.entry(a).or_default().insert(b);
            graph.entry(b).or_default().insert(a);
        }
    }

    graph
}

pub struct LightGrid {
    pub cells: Vec<Vec<u32>>,
    pub size: usize,
}

impl LightGrid {
    /// Reconstrueert het volledige N x N rooster vanuit de ongerichte graaf.
    pub fn from_graph(graph: &Graph) -> Self {
        let total = graph.len();
        let n = (total as f64).sqrt().round() as usize;
        assert_eq!(n * n, total, "De graaf vormt geen vierkant rooster");

        let top_left = *graph
            .iter()
            .filter(|(_, neighbors)| neighbors.len() == 2)
            .map(|(id, _)| id)
            .min()
            .expect("Geen hoekpunt met 2 buren gevonden");

        let mut grid = vec![vec![0; n]; n];
        let mut placed = HashSet::with_capacity(total);

        grid[0][0] = top_left;
        placed.insert(top_left);

        let mut first_right: Vec<u32> = graph[&top_left].iter().copied().collect();
        first_right.sort_unstable();
        grid[0][1] = first_right[0];
        placed.insert(first_right[0]);

        for c in 2..n {
            let prev = grid[0][c - 1];
            let next = *graph[&prev]
                .iter()
                .find(|&&cand| !placed.contains(&cand) && graph[&cand].len() <= 3)
                .expect("Kon bovenste rij niet verder vullen");
            grid[0][c] = next;
            placed.insert(next);
        }

        for r in 1..n {
            for c in 0..n {
                let above = grid[r - 1][c];
                let below = *graph[&above]
                    .iter()
                    .find(|&&cand| !placed.contains(&cand))
                    .expect("Kon vakje onder bovenbuur niet vinden");
                grid[r][c] = below;
                placed.insert(below);
            }
        }

        Self { cells: grid, size: n }
    }

    /// Geeft het ID van het middelste lampje (alleen gedefinieerd bij oneven N).
    pub fn center(&self) -> u32 {
        assert_eq!(self.size % 2, 1, "Roosterbreedte moet oneven zijn voor een midden");
        let mid = self.size / 2;
        self.cells[mid][mid]
    }

    /// Zoekt de roosterpositie `(row, col)` van een lampje op basis van zijn ID.
    pub fn find_rc(&self, target_id: u32) -> (i64, i64) {
        for (r, row) in self.cells.iter().enumerate() {
            for (c, &id) in row.iter().enumerate() {
                if id == target_id {
                    return (r as i64, c as i64);
                }
            }
        }
        panic!("Lampje met ID {target_id} niet gevonden in het rooster");
    }

    /// Berekent de veld-coördinaten `(x, y)` van `target_id` op basis van 3 gegeven ankerpunten:
    /// `anchors` = `[(id1, (x1, y1)), (id2, (x2, y2)), (id3, (x3, y3))]`.
    pub fn map_to_field(&self, anchors: [(u32, (i64, i64)); 3], target_id: u32) -> (i64, i64) {
        let [(id1, (x1, y1)), (id2, (x2, y2)), (id3, (x3, y3))] = anchors;

        let (r1, c1) = self.find_rc(id1);
        let (r2, c2) = self.find_rc(id2);
        let (r3, c3) = self.find_rc(id3);

        let dr2 = r2 - r1;
        let dc2 = c2 - c1;
        let dr3 = r3 - r1;
        let dc3 = c3 - c1;

        let dx2 = x2 - x1;
        let dy2 = y2 - y1;
        let dx3 = x3 - x1;
        let dy3 = y3 - y1;

        let det = dr2 * dc3 - dc2 * dr3;
        assert_ne!(det, 0, "De drie ankerpunten liggen op één rechte lijn!");

        let dx_r = (dx2 * dc3 - dc2 * dx3) / det;
        let dx_c = (dr2 * dx3 - dx2 * dr3) / det;

        let dy_r = (dy2 * dc3 - dc2 * dy3) / det;
        let dy_c = (dr2 * dy3 - dy2 * dr3) / det;

        debug_assert_eq!(x1 + dr2 * dx_r + dc2 * dx_c, x2);
        debug_assert_eq!(y1 + dr2 * dy_r + dc2 * dy_c, y2);
        debug_assert_eq!(x1 + dr3 * dx_r + dc3 * dx_c, x3);
        debug_assert_eq!(y1 + dr3 * dy_r + dc3 * dy_c, y3);

        let (rt, ct) = self.find_rc(target_id);
        let dr_t = rt - r1;
        let dc_t = ct - c1;

        let target_x = x1 + dr_t * dx_r + dc_t * dx_c;
        let target_y = y1 + dr_t * dy_r + dc_t * dy_c;

        (target_x, target_y)
    }
}

impl fmt::Display for LightGrid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let max_id = self
            .cells
            .iter()
            .flatten()
            .copied()
            .max()
            .unwrap_or(0);
        let width = max_id.to_string().len();

        for (r, row) in self.cells.iter().enumerate() {
            for (c, &id) in row.iter().enumerate() {
                if c > 0 {
                    write!(f, " - ")?;
                }
                write!(f, "{id:>width$}")?;
            }
            writeln!(f)?;

            if r + 1 < self.size {
                for c in 0..self.size {
                    if c > 0 {
                        write!(f, "   ")?;
                    }
                    write!(f, "{:>width$}", "|")?;
                }
                writeln!(f)?;
            }
        }

        Ok(())
    }
}