use crate::parser::RoomDef;
use std::collections::HashMap;

/// Bepaalt op diepte `depth` of coördinaat `(row, col)` binnen `root_room` een muur (`#`) is.
/// - `depth == 0`: `root_room` in mundane mode (5x5)
/// - `depth == 1`: `root_room` in recursive mode gevuld met mundane kamers (25x25)
/// - `depth == N`: kaart van `5^(N+1) x 5^(N+1)`
pub fn is_wall(
    rooms: &HashMap<char, RoomDef>,
    root_room: char,
    depth: u32,
    row: usize,
    col: usize,
) -> Result<bool, String> {
    let mut current_name = root_room;
    let mut r = row;
    let mut c = col;

    // Van buiten (depth) naar binnen (1) inzoomen op sub-kamers
    for d in (1..=depth).rev() {
        let sub_size = 5usize.pow(d);
        let sub_r = r / sub_size;
        let sub_c = c / sub_size;

        let room = rooms
            .get(&current_name)
            .ok_or_else(|| format!("Onbekend kamertype: '{current_name}'"))?;

        current_name = room.recursive[sub_r][sub_c];
        r %= sub_size;
        c %= sub_size;
    }

    // Op het diepste niveau (mundane mode, 5x5) uitlezen of het een muur is
    let leaf = rooms
        .get(&current_name)
        .ok_or_else(|| format!("Onbekend kamertype: '{current_name}'"))?;

    Ok(leaf.mundane[r][c] == '#')
}

/// Bouwt het volledige ASCII-plaatje voor een gegeven diepte (handig voor depth = 1 -> 25x25).
pub fn render_map(
    rooms: &HashMap<char, RoomDef>,
    root_room: char,
    depth: u32,
) -> Result<String, String> {
    let size = 5usize.pow(depth + 1);
    let mut out = String::with_capacity(size * (size + 1));

    for r in 0..size {
        if r > 0 {
            out.push('\n');
        }
        for c in 0..size {
            let ch = if is_wall(rooms, root_room, depth, r, c)? {
                '#'
            } else {
                '.'
            };
            out.push(ch);
        }
    }

    Ok(out)
}