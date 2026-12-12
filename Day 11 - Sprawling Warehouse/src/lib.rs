use common::{SvgCell, SvgGrid, bfs_paths};
use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Tile {
    Path,    // '.'
    Crystal, // '#'
    Robot,   // '@'
    Shelter, // 'S'
}

impl Tile {
    pub fn from_char(c: char) -> Self {
        match c {
            '.' => Tile::Path,
            '#' => Tile::Crystal,
            '@' => Tile::Robot,
            'S' => Tile::Shelter,
            _ => panic!("Onbekend tegel-karakter: {c}"),
        }
    }

    pub const fn to_char(self) -> char {
        match self {
            Tile::Path => '.',
            Tile::Crystal => '#',
            Tile::Robot => '@',
            Tile::Shelter => 'S',
        }
    }

    pub const fn is_walkable(self) -> bool {
        !matches!(self, Tile::Crystal)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Coord {
    pub row: usize,
    pub col: usize,
}

impl Coord {
    pub const fn new(row: usize, col: usize) -> Self {
        Self { row, col }
    }

    pub fn neighbors(&self, height: usize, width: usize) -> Vec<Coord> {
        let mut list = Vec::with_capacity(4);
        if let Some(r) = self.row.checked_sub(1) {
            list.push(Coord::new(r, self.col));
        }
        if self.col + 1 < width {
            list.push(Coord::new(self.row, self.col + 1));
        }
        if self.row + 1 < height {
            list.push(Coord::new(self.row + 1, self.col));
        }
        if let Some(c) = self.col.checked_sub(1) {
            list.push(Coord::new(self.row, c));
        }
        list
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    pub const fn label(self) -> &'static str {
        match self {
            Direction::Up => "boven",
            Direction::Down => "onder",
            Direction::Left => "links",
            Direction::Right => "rechts",
        }
    }

    pub fn apply(self, coord: Coord, height: usize, width: usize) -> Option<Coord> {
        match self {
            Direction::Up => coord.row.checked_sub(1).map(|r| Coord::new(r, coord.col)),
            Direction::Down if coord.row + 1 < height => Some(Coord::new(coord.row + 1, coord.col)),
            Direction::Left => coord.col.checked_sub(1).map(|c| Coord::new(coord.row, c)),
            Direction::Right if coord.col + 1 < width => Some(Coord::new(coord.row, coord.col + 1)),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Part2Solution {
    /// Aantal gezamenlijke instructies (stappen).
    pub steps: usize,
    /// De gekozen reeks instructies (`boven`, `onder`, `links`, `rechts`).
    pub instructions: Vec<Direction>,
    /// Posities van alle robots na elke stap (inclusief startpositie op index 0).
    pub states: Vec<Vec<Coord>>,
}

#[derive(Clone, Debug)]
pub struct Region {
    cells: Vec<Vec<Tile>>,
}

/// Bevat alle verzamelde routestatistieken per regio voor Part 1 én eventueel Part 2.
#[derive(Clone, Debug)]
pub struct RegionAnalysis {
    pub robots: Vec<Coord>,
    pub shelters: Vec<Coord>,
    /// `routes[robot_idx][shelter_idx]` = kortste pad (inclusief start & eind), of `None` als onbereikbaar.
    pub routes: Vec<Vec<Option<Vec<Coord>>>>,
}

impl RegionAnalysis {
    pub fn robot_count(&self) -> usize {
        self.robots.len()
    }

    pub fn shelter_count(&self) -> usize {
        self.shelters.len()
    }

    /// Kortste afstand van één robot naar zijn dichtstbijzijnde bereikbare shelter.
    pub fn shortest_steps_for_robot(&self, robot_idx: usize) -> Option<usize> {
        self.routes[robot_idx]
            .iter()
            .flatten()
            .map(|path| path.len() - 1)
            .min()
    }

    /// Kortste route-paden (één per robot naar zijn dichtstbijzijnde shelter).
    pub fn best_paths_per_robot(&self) -> Vec<&Vec<Coord>> {
        self.routes
            .iter()
            .filter_map(|shelter_routes| {
                shelter_routes
                    .iter()
                    .flatten()
                    .min_by_key(|path| path.len())
            })
            .collect()
    }

    /// Totale som van stappen voor alle robots in deze regio (Part 1).
    pub fn total_steps_part1(&self) -> usize {
        self.best_paths_per_robot()
            .into_iter()
            .map(|path| path.len() - 1)
            .sum()
    }

    /// Print een overzichtelijk rapport van robots, shelters en route-opties.
    pub fn print_summary(&self, region_idx: usize) {
        println!(
            "Regio {}: {} robots, {} shelters",
            region_idx + 1,
            self.robot_count(),
            self.shelter_count()
        );

        for (r_idx, robot) in self.robots.iter().enumerate() {
            let options: Vec<String> = self.routes[r_idx]
                .iter()
                .enumerate()
                .filter_map(|(s_idx, route)| {
                    route
                        .as_ref()
                        .map(|path| format!("S{}={} stappen", s_idx + 1, path.len() - 1))
                })
                .collect();

            println!(
                "  Robot {} ({},{}): [{}]",
                r_idx + 1,
                robot.row,
                robot.col,
                options.join(", ")
            );
        }
    }
}

impl Region {
    /// Parseert alle regio's gescheiden door lege regels (`\n\n` of `\r\n\r\n`).
    pub fn parse_all(input: &str) -> Vec<Self> {
        input
            .replace("\r\n", "\n")
            .split("\n\n")
            .map(str::trim)
            .filter(|block| !block.is_empty())
            .map(|block| {
                let cells = block
                    .lines()
                    .map(|line| line.trim().chars().map(Tile::from_char).collect())
                    .collect();
                Self { cells }
            })
            .collect()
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

    /// Analyseert de regio: zoekt alle robots, shelters en kortste paden ertussen (Part 1).
    pub fn analyze(&self) -> RegionAnalysis {
        let mut robots = Vec::new();
        let mut shelters = Vec::new();

        for row in 0..self.height() {
            for col in 0..self.width() {
                let coord = Coord::new(row, col);
                match self.tile_at(coord) {
                    Tile::Robot => robots.push(coord),
                    Tile::Shelter => shelters.push(coord),
                    _ => {}
                }
            }
        }

        let routes = robots
            .iter()
            .map(|&robot_coord| {
                let all_paths = bfs_paths(robot_coord, |&curr| {
                    curr.neighbors(self.height(), self.width())
                        .into_iter()
                        .filter(|&next| self.tile_at(next).is_walkable())
                });

                shelters
                    .iter()
                    .map(|shelter_coord| all_paths.get(shelter_coord).cloned())
                    .collect()
            })
            .collect();

        RegionAnalysis {
            robots,
            shelters,
            routes,
        }
    }

    /// Rendert de regio + de gekozen kortste paden van Part 1 naar een SVG-bestand.
    pub fn save_svg(
        &self,
        analysis: &RegionAnalysis,
        path: &str,
        cell_size: usize,
    ) -> std::io::Result<()> {
        let path_coords: HashSet<Coord> = analysis
            .best_paths_per_robot()
            .into_iter()
            .flatten()
            .copied()
            .collect();

        let mut svg = SvgGrid::new(self.width(), self.height(), cell_size);

        for row in 0..self.height() {
            for col in 0..self.width() {
                let coord = Coord::new(row, col);
                let cell = match self.tile_at(coord) {
                    Tile::Crystal => SvgCell::filled("#45475a", 1.0),
                    Tile::Robot => SvgCell::filled("#f38ba8", 1.0),
                    Tile::Shelter => SvgCell::filled("#89b4fa", 1.0),
                    Tile::Path if path_coords.contains(&coord) => SvgCell::filled("#a6e3a1", 0.85),
                    Tile::Path => SvgCell::filled("#1e1e2e", 0.15),
                };
                svg.set(row, col, cell);
            }
        }

        svg.save_to_file(path)
    }

    /// Zoekt de kortste reeks synchrone instructies via A* + Bucket Queue (Part 2).
    pub fn solve_part2(&self, freeze_at_shelter: bool) -> Option<Part2Solution> {
        const MAX_ROBOTS: usize = 16;

        let h = self.height();
        let w = self.width();
        let grid_len = h * w;

        let mut start_robots = Vec::new();
        let mut is_shelter = vec![false; grid_len];
        let mut dist_to_shelter = vec![u16::MAX; grid_len];
        let mut bfs_q = VecDeque::new();

        for row in 0..h {
            for col in 0..w {
                let coord = Coord::new(row, col);
                let idx = row * w + col;
                match self.tile_at(coord) {
                    Tile::Robot => start_robots.push(idx as u16),
                    Tile::Shelter => {
                        is_shelter[idx] = true;
                        dist_to_shelter[idx] = 0;
                        bfs_q.push_back(coord);
                    }
                    _ => {}
                }
            }
        }

        let num_robots = start_robots.len();
        assert!(
            num_robots <= MAX_ROBOTS,
            "Meer dan {MAX_ROBOTS} robots in één regio ({num_robots})"
        );

        // 1. Multi-source BFS vanaf alle shelters voor exacte ondergrens-afstand per vakje
        while let Some(curr) = bfs_q.pop_front() {
            let curr_dist = dist_to_shelter[curr.row * w + curr.col];
            for next in curr.neighbors(h, w) {
                let n_idx = next.row * w + next.col;
                if self.tile_at(next).is_walkable() && dist_to_shelter[n_idx] == u16::MAX {
                    dist_to_shelter[n_idx] = curr_dist + 1;
                    bfs_q.push_back(next);
                }
            }
        }

        // 2. Voorberekende overgangstabel: step_table[dir_idx][cell_idx] -> next_cell_idx
        let step_table: [Vec<u16>; 4] = std::array::from_fn(|dir_idx| {
            let dir = Direction::ALL[dir_idx];
            (0..grid_len)
                .map(|idx| {
                    if freeze_at_shelter && is_shelter[idx] {
                        return idx as u16;
                    }
                    let coord = Coord::new(idx / w, idx % w);
                    match dir.apply(coord, h, w) {
                        Some(next) if self.tile_at(next).is_walkable() => {
                            (next.row * w + next.col) as u16
                        }
                        _ => idx as u16,
                    }
                })
                .collect()
        });

        let heuristic = |state: &[u16; MAX_ROBOTS]| -> Option<u16> {
            let mut max_d = 0u16;
            for &pos in &state[..num_robots] {
                let d = dist_to_shelter[pos as usize];
                if d == u16::MAX {
                    return None; // Onbereikbare shelter
                }
                if d > max_d {
                    max_d = d;
                }
            }
            Some(max_d)
        };

        let mut start_state = [u16::MAX; MAX_ROBOTS];
        start_state[..num_robots].copy_from_slice(&start_robots);

        let start_h = heuristic(&start_state)?;
        let mut buckets: Vec<Vec<[u16; MAX_ROBOTS]>> = vec![Vec::new(); start_h as usize + 1];
        buckets[start_h as usize].push(start_state);

        let mut g_score: HashMap<[u16; MAX_ROBOTS], u16> = HashMap::new();
        let mut parent: HashMap<[u16; MAX_ROBOTS], ([u16; MAX_ROBOTS], u8)> = HashMap::new();
        g_score.insert(start_state, 0);

        let mut goal_state: Option<[u16; MAX_ROBOTS]> = None;
        let mut f = start_h as usize;

        // 3. A* met Bucket Queue (O(1) push/pop op f = g + h)
        'search: while f < buckets.len() {
            while let Some(current) = buckets[f].pop() {
                let g = g_score[&current];
                let Some(curr_h) = heuristic(&current) else {
                    continue;
                };
                if f != (g + curr_h) as usize {
                    continue; // Verouderde bucket-entry overslaan
                }
                if curr_h == 0 {
                    goal_state = Some(current);
                    break 'search;
                }

                let next_g = g + 1;
                for dir_idx in 0..4u8 {
                    let table = &step_table[dir_idx as usize];
                    let mut next_state = [u16::MAX; MAX_ROBOTS];
                    for i in 0..num_robots {
                        next_state[i] = table[current[i] as usize];
                    }

                    if g_score.get(&next_state).is_none_or(|&old_g| next_g < old_g) {
                        let Some(next_h) = heuristic(&next_state) else {
                            continue;
                        };
                        let next_f = (next_g + next_h) as usize;
                        if next_f >= buckets.len() {
                            buckets.resize_with(next_f + 1, Vec::new);
                        }
                        g_score.insert(next_state, next_g);
                        parent.insert(next_state, (current, dir_idx));
                        buckets[next_f].push(next_state);
                    }
                }
            }
            f += 1;
        }

        let goal = goal_state?;
        let unpack = |state: &[u16; MAX_ROBOTS]| -> Vec<Coord> {
            state[..num_robots]
                .iter()
                .map(|&idx| Coord::new(idx as usize / w, idx as usize % w))
                .collect()
        };

        let mut states = vec![unpack(&goal)];
        let mut instructions = Vec::new();
        let mut cursor = goal;

        while let Some(&(prev, dir_idx)) = parent.get(&cursor) {
            instructions.push(Direction::ALL[dir_idx as usize]);
            states.push(unpack(&prev));
            cursor = prev;
        }

        instructions.reverse();
        states.reverse();

        Some(Part2Solution {
            steps: instructions.len(),
            instructions,
            states,
        })
    }

    /// Rendert alle bezochte vakjes van alle robots tijdens de synchrone route naar een SVG (Part 2).
    pub fn save_svg_part2(
        &self,
        solution: &Part2Solution,
        path: &str,
        cell_size: usize,
    ) -> std::io::Result<()> {
        let visited: HashSet<Coord> = solution
            .states
            .iter()
            .flat_map(|state| state.iter().copied())
            .collect();

        let mut svg = SvgGrid::new(self.width(), self.height(), cell_size);

        for row in 0..self.height() {
            for col in 0..self.width() {
                let coord = Coord::new(row, col);
                let cell = match self.tile_at(coord) {
                    Tile::Crystal => SvgCell::filled("#45475a", 1.0),
                    Tile::Robot => SvgCell::filled("#f38ba8", 1.0),
                    Tile::Shelter => SvgCell::filled("#89b4fa", 1.0),
                    Tile::Path if visited.contains(&coord) => SvgCell::filled("#a6e3a1", 0.85),
                    Tile::Path => SvgCell::filled("#1e1e2e", 0.15),
                };
                svg.set(row, col, cell);
            }
        }

        svg.save_to_file(path)
    }
}

impl fmt::Display for Region {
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

    const EXAMPLE_INPUT: &str = concat!(
        "###################\n",
        "#@#...#@....#@....#\n",
        "#.#.#.#.###.#.#####\n",
        "#...#.#.#.#.#.#...#\n",
        "#.#####.#.#.#.#.#.#\n",
        "#....S#...#S#...#S#\n",
        "###################\n",
        "\n",
        "#########################\n",
        "#@..#.#@....#@..#.#@....#\n",
        "#.###.#.#####.#.#.#####.#\n",
        "#.....#.#...#.#.#.#.#...#\n",
        "#####.#.#.###.###.#.#.###\n",
        "#....S#....S#....S#....S#\n",
        "#########################\n",
        "\n",
        "#########################\n",
        "#@..#...#@....#.#@......#\n",
        "#.#.#.#.#.#####.#.#.#####\n",
        "#.#...#.#.#.....#.#.....#\n",
        "#.#######.#.###.#.#####.#\n",
        "#...#...#.#...#.#.#...#.#\n",
        "#.#.#.###.###.#.#.###.#.#\n",
        "#.#....S#.....#S#...#..S#\n",
        "#########################\n",
    );

    #[test]
    fn test_example_regions_individually() {
        let regions = Region::parse_all(EXAMPLE_INPUT);
        assert_eq!(regions.len(), 3);

        // Regio 1: 3 robots, 3 shelters -> 8 + 8 + 12 = 28
        let r1 = regions[0].analyze();
        assert_eq!(r1.robot_count(), 3);
        assert_eq!(r1.shelter_count(), 3);
        assert_eq!(r1.shortest_steps_for_robot(0), Some(8));
        assert_eq!(r1.shortest_steps_for_robot(1), Some(8));
        assert_eq!(r1.shortest_steps_for_robot(2), Some(12));
        assert_eq!(r1.total_steps_part1(), 28);

        // Regio 2: 4 robots, 4 shelters -> 8 + 8 + 8 + 12 = 36
        let r2 = regions[1].analyze();
        assert_eq!(r2.robot_count(), 4);
        assert_eq!(r2.shelter_count(), 4);
        assert_eq!(r2.shortest_steps_for_robot(0), Some(8));
        assert_eq!(r2.shortest_steps_for_robot(1), Some(8));
        assert_eq!(r2.shortest_steps_for_robot(2), Some(8));
        assert_eq!(r2.shortest_steps_for_robot(3), Some(12));
        assert_eq!(r2.total_steps_part1(), 36);

        // Regio 3: 3 robots, 3 shelters -> 12 + 24 + 12 = 48
        let r3 = regions[2].analyze();
        assert_eq!(r3.robot_count(), 3);
        assert_eq!(r3.shelter_count(), 3);
        assert_eq!(r3.shortest_steps_for_robot(0), Some(12));
        assert_eq!(r3.shortest_steps_for_robot(1), Some(24));
        assert_eq!(r3.shortest_steps_for_robot(2), Some(12));
        assert_eq!(r3.total_steps_part1(), 48);
    }

    #[test]
    fn test_example_combined_product() {
        let product: usize = Region::parse_all(EXAMPLE_INPUT)
            .iter()
            .map(|region| region.analyze().total_steps_part1())
            .product();

        assert_eq!(product, 28 * 36 * 48);
    }

    #[test]
    fn test_example_part2_synchronized() {
        let regions = Region::parse_all(EXAMPLE_INPUT);

        let freeze_steps: Vec<usize> = regions
            .iter()
            .map(|r| r.solve_part2(true).unwrap().steps)
            .collect();
        assert_eq!(freeze_steps, vec![21, 16, 33]);
        assert_eq!(freeze_steps.iter().product::<usize>(), 21 * 16 * 33);
    }
}