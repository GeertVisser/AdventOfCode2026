use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoomDef {
    pub name: char,
    pub size: usize,
    pub recursive: Vec<Vec<char>>,
    pub mundane: Vec<Vec<char>>,
}

fn parse_grid(lines: &[&str], expected_size: usize) -> Result<Vec<Vec<char>>, String> {
    if lines.len() != expected_size {
        return Err(format!(
            "Verwachtte {expected_size} regels voor grid, kreeg {}",
            lines.len()
        ));
    }

    let mut grid = Vec::with_capacity(expected_size);
    for (r, line) in lines.iter().enumerate() {
        let chars: Vec<char> = line.trim().chars().collect();
        if chars.len() != expected_size {
            return Err(format!(
                "Verwachtte {expected_size} karakters op rij {r}, kreeg {} ('{line}')",
                chars.len()
            ));
        }
        grid.push(chars);
    }
    Ok(grid)
}

pub fn parse_schematic(input: &str) -> Result<HashMap<char, RoomDef>, String> {
    let lines: Vec<&str> = input
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();

    if lines.len() < 3 {
        return Err("Input bevat te weinig regels".to_string());
    }

    let size = lines[1].chars().count();
    let block_len = 1 + 2 * size;

    if lines.len() % block_len != 0 {
        return Err(format!(
            "Aantal niet-lege regels ({}) is geen veelvoud van {block_len}",
            lines.len()
        ));
    }

    let mut rooms = HashMap::with_capacity(lines.len() / block_len);

    for chunk in lines.chunks_exact(block_len) {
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

        let recursive = parse_grid(&chunk[1..=size], size)?;
        let mundane = parse_grid(&chunk[size + 1..block_len], size)?;

        rooms.insert(
            name,
            RoomDef {
                name,
                size,
                recursive,
                mundane,
            },
        );
    }

    Ok(rooms)
}