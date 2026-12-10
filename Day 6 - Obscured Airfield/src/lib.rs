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

        // Kies de hoek met het laagste ID als linksboven (0, 0) voor deterministische output
        let top_left = *graph
            .iter()
            .filter(|(_, neighbors)| neighbors.len() == 2)
            .map(|(id, _)| id)
            .min()
            .expect("Geen hoekpunt met 2 buren gevonden");

        let mut grid = vec![vec![0; n]; n];
        let mut placed = HashSet::with_capacity(total);

        // 1. Linkerbovenhoek plaatsen
        grid[0][0] = top_left;
        placed.insert(top_left);

        // 2. Bovenste rij vullen (alleen rand-nodes met <= 3 buren)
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

        // 3. Elke volgende rij vullen: elk vakje (r, c) is de enige overgebleven buur van (r - 1, c)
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
}

/// Zorgt dat `println!("{grid}");` het rooster netjes uitgelijnd met verbindingslijntjes toont.
impl fmt::Display for LightGrid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Bepaal de breedte van het grootste getal zodat kolommen netjes uitlijnen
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