pub const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

pub fn color_index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        other => panic!("Onbekende kleur: {other}"),
    }
}

pub fn step_distance(from: char, to: char) -> u32 {
    let diff = (color_index(to) + 6 - color_index(from)) % 6;
    if diff == 0 { 6 } else { diff as u32 }
}