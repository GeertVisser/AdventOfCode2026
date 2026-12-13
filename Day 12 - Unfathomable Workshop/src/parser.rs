use std::collections::HashMap;

pub const ROOM_SIZE: usize = 19;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomDef {
    pub name: char,
    /// Bovenste 19x19 grid: verwijzingen naar sub-kamertypes
    pub recursive: [[char; ROOM_SIZE]; ROOM_SIZE],
    /// Onderste 19x19 grid: muren ('#') en vloer ('.')
    pub mundane: [[char; ROOM_SIZE]; ROOM_SIZE],
}

fn parse_19x19(lines: &[&str]) -> Result<[[char; ROOM_SIZE]; ROOM_SIZE], String> {
    if lines.len() != ROOM_SIZE {
        return Err(format!(
            "Verwachtte {ROOM_SIZE} regels voor grid, kreeg {}",
            lines.len()
        ));
    }

    let mut grid = [[' '; ROOM_SIZE]; ROOM_SIZE];
    for (r, line) in lines.iter().enumerate() {
        let chars: Vec<char> = line.trim().chars().collect();
        if chars.len() != ROOM_SIZE {
            return Err(format!(
                "Verwachtte {ROOM_SIZE} karakters op rij {r}, kreeg {} ('{line}')",
                chars.len()
            ));
        }
        grid[r].copy_from_slice(&chars);
    }
    Ok(grid)
}

/// Parset het schematic-bestand (39 niet-lege regels per kamertype: 1 header + 19 + 19).
pub fn parse_schematic(input: &str) -> Result<HashMap<char, RoomDef>, String> {
    const BLOCK_LEN: usize = 1 + 2 * ROOM_SIZE;

    let lines: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();

    if lines.len() % BLOCK_LEN != 0 {
        return Err(format!(
            "Aantal niet-lege regels ({}) is geen veelvoud van {BLOCK_LEN}",
            lines.len()
        ));
    }

    let mut rooms = HashMap::with_capacity(lines.len() / BLOCK_LEN);

    for chunk in lines.chunks_exact(BLOCK_LEN) {
        let header = chunk[0];
        let name = header
            .strip_prefix("Room \"")
            .and_then(|s| s.strip_suffix("\":"))
            .and_then(|s| {
                let mut chars = s.chars();
                let c = chars.next()?;
                chars.next().is_none().then_some(c)
            })
            .ok_or_else(|| format!("Ongeldige kamer-header: '{header}'"))?;

        let recursive = parse_19x19(&chunk[1..=ROOM_SIZE])?;
        let mundane = parse_19x19(&chunk[ROOM_SIZE + 1..BLOCK_LEN])?;

        rooms.insert(
            name,
            RoomDef {
                name,
                recursive,
                mundane,
            },
        );
    }

    Ok(rooms)
}