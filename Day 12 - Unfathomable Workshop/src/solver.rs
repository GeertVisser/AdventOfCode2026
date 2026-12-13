use crate::grid::is_wall;
use crate::parser::RoomDef;
use common::pathfinding::dijkstra_all;
use std::collections::{HashMap, VecDeque};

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

pub type DoorMatrix = [[Option<u64>; 4]; 4];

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

fn lift_room_matrix(
    room: &RoomDef,
    prev_level: &HashMap<char, DoorMatrix>,
) -> Result<DoorMatrix, String> {
    let n = room.size;
    let mut matrix = [[None; 4]; 4];

    let mut sub_matrices = vec![vec![&[[None; 4]; 4]; n]; n];
    for r in 0..n {
        for c in 0..n {
            let ch = room.recursive[r][c];
            sub_matrices[r][c] = prev_level
                .get(&ch)
                .ok_or_else(|| format!("Onbekende sub-kamer '{ch}' in '{}'", room.name))?;
        }
    }

    for start_side in Side::ALL {
        let s_idx = start_side as usize;

        let starts = (0..n).map(|i| {
            let (sr, sc) = match start_side {
                Side::North => (0, i),
                Side::East => (i, n - 1),
                Side::South => (n - 1, i),
                Side::West => (i, 0),
            };
            ((sr, sc, s_idx), 0u64)
        });

        let best = dijkstra_all(starts, |&(r, c, side)| {
            let mut edges = Vec::with_capacity(5);

            // 1. Oversteek binnen dezelfde sub-kamer (r, c) naar de andere deuren
            let sub_mat = sub_matrices[r][c];
            for (next_side, &maybe_cost) in sub_mat[side].iter().enumerate() {
                if let Some(internal_cost) = maybe_cost {
                    edges.push(((r, c, next_side), internal_cost));
                }
            }

            // 2. Door de deur naar de aangrenzende sub-kamer stappen (1 stap)
            let neighbor = match side {
                0 if r > 0 => Some((r - 1, c, 2)),
                1 if c + 1 < n => Some((r, c + 1, 3)),
                2 if r + 1 < n => Some((r + 1, c, 0)),
                3 if c > 0 => Some((r, c - 1, 1)),
                _ => None,
            };

            if let Some((nr, nc, n_side)) = neighbor {
                edges.push(((nr, nc, n_side), 1));
            }

            edges
        });

        for end_side in Side::ALL {
            let e_idx = end_side as usize;
            let min_exit = (0..n)
                .filter_map(|i| {
                    let (er, ec) = match end_side {
                        Side::North => (0, i),
                        Side::East => (i, n - 1),
                        Side::South => (n - 1, i),
                        Side::West => (i, 0),
                    };
                    best.get(&(er, ec, e_idx)).copied()
                })
                .min();

            matrix[s_idx][e_idx] = min_exit;
        }
    }

    Ok(matrix)
}

pub fn solve_shortest_crossing(
    rooms: &HashMap<char, RoomDef>,
    root_room: char,
    expansions: usize,
) -> Result<u64, String> {
    let mut current_level: HashMap<char, DoorMatrix> = HashMap::with_capacity(rooms.len());
    for (&name, room) in rooms {
        current_level.insert(name, compute_mundane_matrix(room)?);
    }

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

/// Vindt de exacte coördinaten `(row, col)` van het kortste pad van de linkerrand (West)
/// naar de rechterrand (East) op diepte 1 (`K^2 x K^2`, bijv. 25x25 of 361x361).
pub fn find_shortest_path_depth1(
    rooms: &HashMap<char, RoomDef>,
    root_room: char,
) -> Result<Vec<(usize, usize)>, String> {
    let root = rooms
        .get(&root_room)
        .ok_or_else(|| format!("Hoofdkamer '{root_room}' niet gevonden"))?;
    let total_size = root.size * root.size;

    let mut dist = vec![vec![u64::MAX; total_size]; total_size];
    let mut parent = vec![vec![None::<(usize, usize)>; total_size]; total_size];
    let mut queue = VecDeque::new();

    for r in 0..total_size {
        if !is_wall(rooms, root_room, 1, r, 0)? {
            dist[r][0] = 0;
            queue.push_back((r, 0));
        }
    }

    let mut goal_pos = None;

    while let Some((r, c)) = queue.pop_front() {
        if c == total_size - 1 {
            goal_pos = Some((r, c));
            break;
        }

        let next_d = dist[r][c] + 1;
        let neighbors = [
            (r.wrapping_sub(1), c),
            (r + 1, c),
            (r, c.wrapping_sub(1)),
            (r, c + 1),
        ];

        for (nr, nc) in neighbors {
            if nr < total_size
                && nc < total_size
                && dist[nr][nc] == u64::MAX
                && !is_wall(rooms, root_room, 1, nr, nc)?
            {
                dist[nr][nc] = next_d;
                parent[nr][nc] = Some((r, c));
                queue.push_back((nr, nc));
            }
        }
    }

    let mut curr = goal_pos
        .ok_or_else(|| format!("Geen pad gevonden op diepte 1 voor kamer '{root_room}'"))?;
    let mut path = vec![curr];

    while let Some(prev) = parent[curr.0][curr.1] {
        path.push(prev);
        curr = prev;
    }

    path.reverse();
    Ok(path)
}

use common::pathfinding::dijkstra_shortest_path;

/// Reconstrueert het macro-pad op de bovenste twee niveaus (`K^2 x K^2`, bijv. 361x361)
/// voor `root_room` na `expansions` recursieve expansies (bijv. niveau 9).
pub fn find_macro_path_top_two_levels(
    rooms: &HashMap<char, RoomDef>,
    root_room: char,
    expansions: usize,
) -> Result<Vec<(usize, usize)>, String> {
    let mut levels: Vec<HashMap<char, DoorMatrix>> = Vec::with_capacity(expansions + 2);

    let mut level0 = HashMap::with_capacity(rooms.len());
    for (&name, room) in rooms {
        level0.insert(name, compute_mundane_matrix(room)?);
    }
    levels.push(level0);

    for _ in 0..=expansions {
        let prev = levels.last().unwrap();
        let mut next_level = HashMap::with_capacity(rooms.len());
        for (&name, room) in rooms {
            next_level.insert(name, lift_room_matrix(room, prev)?);
        }
        levels.push(next_level);
    }

    // Hulpfunctie om binnen elke willekeurige kamer op `level_idx` het pad van `in_side`
    // naar `out_side` over zijn KxK sub-kamers op te vragen.
    let trace_room = |room_char: char,
                      level_idx: usize,
                      start_filter: Option<(usize, usize, usize)>,
                      in_side: usize,
                      end_filter: Option<(usize, usize, usize)>,
                      out_side: usize|
     -> Result<Vec<(usize, usize, usize, usize)>, String> {
        let room = rooms
            .get(&room_char)
            .ok_or_else(|| format!("Onbekende kamer '{room_char}'"))?;
        let n = room.size;
        let sub_level = &levels[level_idx - 1];

        let starts: Vec<((usize, usize, usize), u64)> = if let Some(s) = start_filter {
            vec![(s, 0)]
        } else {
            (0..n)
                .map(|i| {
                    let (sr, sc) = match in_side {
                        0 => (0, i),
                        1 => (i, n - 1),
                        2 => (n - 1, i),
                        _ => (i, 0),
                    };
                    ((sr, sc, in_side), 0)
                })
                .collect()
        };

        let (_, states) = dijkstra_shortest_path(
            starts,
            |&(r, c, side)| {
                let mut edges = Vec::with_capacity(5);
                let ch = room.recursive[r][c];
                let sub_mat = &sub_level[&ch];
                for (next_side, &maybe_cost) in sub_mat[side].iter().enumerate() {
                    if let Some(cost) = maybe_cost {
                        edges.push(((r, c, next_side), cost));
                    }
                }
                let neighbor = match side {
                    0 if r > 0 => Some((r - 1, c, 2)),
                    1 if c + 1 < n => Some((r, c + 1, 3)),
                    2 if r + 1 < n => Some((r + 1, c, 0)),
                    3 if c > 0 => Some((r, c - 1, 1)),
                    _ => None,
                };
                if let Some((nr, nc, n_side)) = neighbor {
                    edges.push(((nr, nc, n_side), 1));
                }
                edges
            },
            |&(r, c, side)| {
                if let Some(target) = end_filter {
                    (r, c, side) == target
                } else {
                    side == out_side
                        && match out_side {
                            0 => r == 0,
                            1 => c + 1 == n,
                            2 => r + 1 == n,
                            _ => c == 0,
                        }
                }
            },
        )
        .ok_or_else(|| format!("Geen pad gevonden in kamer '{room_char}' op niveau {level_idx}"))?;

        // Groepeer opeenvolgende (r, c, entry_side) en (r, c, exit_side) per bezochte sub-kamer
        let mut visits = Vec::new();
        let mut i = 0;
        while i < states.len() {
            let (r, c, entry_s) = states[i];
            let mut exit_s = entry_s;
            while i + 1 < states.len() && states[i + 1].0 == r && states[i + 1].1 == c {
                i += 1;
                exit_s = states[i].2;
            }
            visits.push((r, c, entry_s, exit_s));
            i += 1;
        }
        Ok(visits)
    };

    let top_level = levels.len() - 1;
    let k = rooms[&root_room].size;
    let top_visits = trace_room(root_room, top_level, None, 3, None, 1)?;

    // Vouw elke bezochte top-subkamer één niveau dieper uit naar het 361x361 macro-grid
    let mut macro_coords = Vec::new();
    for (tr, tc, entry_s, exit_s) in top_visits {
        let sub_char = rooms[&root_room].recursive[tr][tc];
        let sub_visits = trace_room(sub_char, top_level - 1, None, entry_s, None, exit_s)?;
        for (sr, sc, _, _) in sub_visits {
            let coord = (tr * k + sr, tc * k + sc);
            if macro_coords.last() != Some(&coord) {
                macro_coords.push(coord);
            }
        }
    }

    Ok(macro_coords)
}