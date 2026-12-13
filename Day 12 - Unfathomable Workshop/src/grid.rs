use crate::parser::RoomDef;
use std::collections::HashMap;

/// Bepaalt op diepte `depth` of coördinaat `(row, col)` binnen `root_room` een muur (`#`) is.
/// Bij een KxK-kamer heeft diepte `depth` totale afmeting `K^(depth + 1) x K^(depth + 1)`.
pub fn is_wall(
    rooms: &HashMap<char, RoomDef>,
    root_room: char,
    depth: u32,
    row: usize,
    col: usize,
) -> Result<bool, String> {
    let root = rooms
        .get(&root_room)
        .ok_or_else(|| format!("Onbekend kamertype: '{root_room}'"))?;
    let base = root.size;

    let mut current_name = root_room;
    let mut r = row;
    let mut c = col;

    for d in (1..=depth).rev() {
        let sub_size = base.pow(d);
        let sub_r = r / sub_size;
        let sub_c = c / sub_size;

        let room = rooms
            .get(&current_name)
            .ok_or_else(|| format!("Onbekend kamertype: '{current_name}'"))?;

        current_name = room.recursive[sub_r][sub_c];
        r %= sub_size;
        c %= sub_size;
    }

    let leaf = rooms
        .get(&current_name)
        .ok_or_else(|| format!("Onbekend kamertype: '{current_name}'"))?;

    Ok(leaf.mundane[r][c] == '#')
}

/// Bouwt het volledige ASCII-plaatje voor een gegeven diepte.
pub fn render_map(
    rooms: &HashMap<char, RoomDef>,
    root_room: char,
    depth: u32,
) -> Result<String, String> {
    let root = rooms
        .get(&root_room)
        .ok_or_else(|| format!("Onbekend kamertype: '{root_room}'"))?;
    let size = root.size.pow(depth + 1);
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