use crate::parser::RoomDef;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

/// De 4 buitenmuren / deuropeningen van elke kamer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum Side {
    North = 0,
    East = 1,
    South = 2,
    West = 3,
}

impl Side {
    pub const ALL: [Side; 4] = [Side::North, Side::East, Side::South, Side::West];
}

/// Afstandsmatrix tussen de 4 deuren van één kamer op een bepaald expansieniveau.
/// `dist[from][to]` = minimum aantal stappen van deuropening `from` naar deuropening `to`.
pub type DoorMatrix = [[Option<u64>; 4]; 4];

/// Vindt de unieke deuropening (`.`) op elke van de 4 buitenranden van een mundane room.
fn find_mundane_doors(room: &RoomDef) -> Result<[(usize, usize); 4], String> {
    let n = room.size;

    let find_unique = |coords: Vec<(usize, usize)>, side_name: &str| -> Result<(usize, usize), String> {
        let open: Vec<(usize, usize)> = coords
            .into_iter()
            .filter(|&(r, c)| room.mundane[r][c] == '.')
            .collect();
        if open.len() != 1 {
            return Err(format!(
                "Kamer '{}' heeft {} openingen aan de {side_name}-kant (verwachtte 1)",
                room.name,
                open.len()
            ));
        }
        Ok(open[0])
    };

    let north = find_unique((0..n).map(|c| (0, c)).collect(), "Noord")?;
    let east = find_unique((0..n).map(|r| (r, n - 1)).collect(), "Oost")?;
    let south = find_unique((0..n).map(|c| (n - 1, c)).collect(), "Zuid")?;
    let west = find_unique((0..n).map(|r| (r, 0)).collect(), "West")?;

    Ok([north, east, south, west])
}

/// Niveau 0: berekent via BFS de 4x4 deur-afstanden voor een kamer in mundane mode.
fn compute_mundane_matrix(room: &RoomDef) -> Result<DoorMatrix, String> {
    let n = room.size;
    let doors = find_mundane_doors(room)?;
    let mut matrix = [[None; 4]; 4];

    for (start_idx, &start_pos) in doors.iter().enumerate() {
        let mut dist = vec![vec![None::<u64>; n]; n];
        let mut queue = VecDeque::new();

        dist[start_pos.0][start_pos.1] = Some(0);
        queue.push_back(start_pos);

        while let Some((r, c)) = queue.pop_front() {
            let d = dist[r][c].unwrap();
            let neighbors = [
                (r.wrapping_sub(1), c),
                (r + 1, c),
                (r, c.wrapping_sub(1)),
                (r, c + 1),
            ];

            for (nr, nc) in neighbors {
                if nr < n && nc < n && room.mundane[nr][nc] == '.' && dist[nr][nc].is_none() {
                    dist[nr][nc] = Some(d + 1);
                    queue.push_back((nr, nc));
                }
            }
        }

        for (end_idx, &end_pos) in doors.iter().enumerate() {
            matrix[start_idx][end_idx] = dist[end_pos.0][end_pos.1];
        }
    }

    Ok(matrix)
}

/// Niveau k -> k+1: berekent de 4x4 deur-afstanden voor `room` op basis van de matrices
/// van zijn KxK sub-kamers op niveau k.
fn lift_room_matrix(
    room: &RoomDef,
    prev_level: &HashMap<char, DoorMatrix>,
) -> Result<DoorMatrix, String> {
    let n = room.size;
    let mut matrix = [[None; 4]; 4];

    // Haal voor elk vakje (r, c) de DoorMatrix van het bijbehorende sub-kamertype op
    let mut sub_matrices = vec![vec![&[[None; 4]; 4]; n]; n];
    for r in 0..n {
        for c in 0..n {
            let ch = room.recursive[r][c];
            sub_matrices[r][c] = prev_level
                .get(&ch)
                .ok_or_else(|| format!("Onbekende sub-kamer '{ch}' in '{}'", room.name))?;
        }
    }

    // Zoek in elke sub-kamer aan de buitenrand de exacte sub-kamer waar de buitendeur zit!
    // Let op: op diepte > 0 zit de buitendeur van de grote kamer in de sub-kamer die op
    // dezelfde relatieve positie langs de rand ligt als de mundane-deur van `room`!
    // Wacht: nee! Elke sub-kamer heeft zelf maar 1 deur aan elke zijde, en langs de buitenrand
    // zijn ALLE K sub-kamers van buiten bereikbaar (elk heeft immers 1 opening op zijn buitenmuur!).
    // De start van de grote kamer is daarom elke buitendeur langs die rand (minimale afstand over alle K).

    for start_side in Side::ALL {
        let s_idx = start_side as usize;

        // Knoop-index: (r * n + c) * 4 + side_idx
        let total_nodes = n * n * 4;
        let mut best = vec![u64::MAX; total_nodes];
        let mut heap = BinaryHeap::new();

        // Initialiseer alle K mogelijke ingangsdeuren langs `start_side` met afstand 0
        for i in 0..n {
            let (sr, sc) = match start_side {
                Side::North => (0, i),
                Side::East => (i, n - 1),
                Side::South => (n - 1, i),
                Side::West => (i, 0),
            };
            let node = (sr * n + sc) * 4 + s_idx;
            best[node] = 0;
            heap.push(Reverse((0u64, sr, sc, s_idx)));
        }

        while let Some(Reverse((cost, r, c, side))) = heap.pop() {
            let node = (r * n + c) * 4 + side;
            if cost > best[node] {
                continue;
            }

            // 1. Binnen dezelfde sub-kamer (r, c) naar een van de andere 3 deuren lopen
            let sub_mat = sub_matrices[r][c];
            for next_side in 0..4 {
                if let Some(internal_cost) = sub_mat[side][next_side] {
                    let next_cost = cost + internal_cost;
                    let next_node = (r * n + c) * 4 + next_side;
                    if next_cost < best[next_node] {
                        best[next_node] = next_cost;
                        heap.push(Reverse((next_cost, r, c, next_side)));
                    }
                }
            }

            // 2. Door de huidige deur heen stappen naar de aangrenzende sub-kamer (kost 1 stap)
            let neighbor = match side {
                0 if r > 0 => Some((r - 1, c, 2)),     // North -> South van (r-1, c)
                1 if c + 1 < n => Some((r, c + 1, 3)), // East  -> West  van (r, c+1)
                2 if r + 1 < n => Some((r + 1, c, 0)), // South -> North van (r+1, c)
                3 if c > 0 => Some((r, c - 1, 1)),     // West  -> East  van (r, c-1)
                _ => None,
            };

            if let Some((nr, nc, n_side)) = neighbor {
                let next_cost = cost + 1;
                let next_node = (nr * n + nc) * 4 + n_side;
                if next_cost < best[next_node] {
                    best[next_node] = next_cost;
                    heap.push(Reverse((next_cost, nr, nc, n_side)));
                }
            }
        }

        // Lees voor elke uitgangszijde de kortste afstand over alle K sub-kamers langs die rand
        for end_side in Side::ALL {
            let e_idx = end_side as usize;
            let mut min_exit = u64::MAX;

            for i in 0..n {
                let (er, ec) = match end_side {
                    Side::North => (0, i),
                    Side::East => (i, n - 1),
                    Side::South => (n - 1, i),
                    Side::West => (i, 0),
                };
                let node = (er * n + ec) * 4 + e_idx;
                min_exit = min_exit.min(best[node]);
            }

            if min_exit < u64::MAX {
                matrix[s_idx][e_idx] = Some(min_exit);
            }
        }
    }

    Ok(matrix)
}

/// Berekent het minimum aantal stappen van de linkerrand (West) naar de rechterrand (East)
/// van `root_room` na `expansions` recursieve expansies (+ 1 mundane deployment).
/// - `expansions == 0`: alleen `root_room` in recursive mode + mundane deploy (voorbeeld = 40)
/// - `expansions == 8`: 8 recursieve expansies + mundane deploy (voorbeeld = 19_472_200)
pub fn solve_shortest_crossing(
    rooms: &HashMap<char, RoomDef>,
    root_room: char,
    expansions: usize,
) -> Result<u64, String> {
    // Niveau 0: mundane matrices voor alle kamertypes
    let mut current_level: HashMap<char, DoorMatrix> = HashMap::with_capacity(rooms.len());
    for (&name, room) in rooms {
        current_level.insert(name, compute_mundane_matrix(room)?);
    }

    // Til `expansions + 1` keer op (1x voor de initiële recursive deployment van T,
    // plus `expansions` keer voor de recursieve expansies)
    for _ in 0..=expansions {
        let mut next_level = HashMap::with_capacity(rooms.len());
        for (&name, room) in rooms {
            next_level.insert(name, lift_room_matrix(room, &current_level)?);
        }
        current_level = next_level;
    }

    let root_matrix = current_level
        .get(&root_room)
        .ok_or_else(|| format!("Hoofdkamer '{root_room}' niet gevonden"))?;

    root_matrix[Side::West as usize][Side::East as usize]
        .ok_or_else(|| format!("Geen pad gevonden van West naar Oost in kamer '{root_room}'"))
}