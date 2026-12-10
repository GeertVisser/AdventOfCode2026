use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coord {
    pub x: i64,
    pub y: i64,
}

#[derive(Debug, Clone)]
pub enum Rule {
    At(Coord),
    Offset { dx: i64, dy: i64, from: String },
    Between(String, String),
}

fn parse_coord(s: &str) -> Coord {
    let (x_str, y_str) = s.trim().split_once(',').expect("Ongeldige coördinaat");
    Coord {
        x: x_str.trim().parse().unwrap(),
        y: y_str.trim().parse().unwrap(),
    }
}

/// Parseert alle regels naar een lijst zodat dubbele en impliciete regels behouden blijven.
pub fn parse_rules(input: &str) -> Vec<(String, Rule)> {
    let mut rules = Vec::new();

    for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let (target, expr) = line.split_once(" is ").expect("Ongeldige regel");
        let target = target.trim().to_string();

        let rule = if let Some(coord_str) = expr.strip_prefix("at ") {
            Rule::At(parse_coord(coord_str))
        } else if let Some(rest) = expr.strip_prefix("between ") {
            let (a, b) = rest.split_once(" and ").expect("Ongeldige between-regel");
            Rule::Between(a.trim().to_string(), b.trim().to_string())
        } else if let Some((offset_str, from)) = expr.split_once(" from ") {
            let delta = parse_coord(offset_str);
            Rule::Offset {
                dx: delta.x,
                dy: delta.y,
                from: from.trim().to_string(),
            }
        } else {
            panic!("Onbekende regelvorm: {line}");
        };

        rules.push((target, rule));
    }

    rules
}

/// Lost iteratief en bidirectioneel alle coördinaten op met duidelijke voortgangslogging.
pub fn resolve_target(target: &str, rules: &[(String, Rule)]) -> Coord {
    let mut map: HashMap<String, Coord> = HashMap::new();

    // 1. Direct bekende 'is at x,y' locaties
    for (name, rule) in rules {
        if let Rule::At(coord) = rule {
            if map.insert(name.clone(), *coord).is_none() {
                println!("[Init] {name} = ({}, {})", coord.x, coord.y);
            }
        }
    }

    // 2. Propageer in beide richtingen tot 'target' bekend is
    let mut round = 0;
    loop {
        if let Some(&ans) = map.get(target) {
            println!("[Klaar na ronde {round}] {target} = ({}, {})", ans.x, ans.y);
            return ans;
        }

        round += 1;
        let mut progress = false;

        for (name, rule) in rules {
            match rule {
                Rule::At(_) => {}

                Rule::Offset { dx, dy, from } => {
                    if !map.contains_key(name) {
                        if let Some(&base) = map.get(from) {
                            let c = Coord { x: base.x + dx, y: base.y + dy };
                            println!("[Ronde {round}] {name} = ({}, {}) via offset van {from}", c.x, c.y);
                            map.insert(name.clone(), c);
                            progress = true;
                        }
                    } else if !map.contains_key(from) {
                        let t = map[name];
                        let c = Coord { x: t.x - dx, y: t.y - dy };
                        println!("[Ronde {round}] {from} = ({}, {}) terugberekend uit {name}", c.x, c.y);
                        map.insert(from.clone(), c);
                        progress = true;
                    }
                }

                Rule::Between(a, b) => {
                    match (map.get(name).copied(), map.get(a).copied(), map.get(b).copied()) {
                        (None, Some(ca), Some(cb)) => {
                            let c = Coord { x: (ca.x + cb.x) / 2, y: (ca.y + cb.y) / 2 };
                            println!("[Ronde {round}] {name} = ({}, {}) tussen {a} en {b}", c.x, c.y);
                            map.insert(name.clone(), c);
                            progress = true;
                        }
                        (Some(ct), Some(ca), None) => {
                            let c = Coord { x: 2 * ct.x - ca.x, y: 2 * ct.y - ca.y };
                            println!("[Ronde {round}] {b} = ({}, {}) terugberekend uit {name} en {a}", c.x, c.y);
                            map.insert(b.clone(), c);
                            progress = true;
                        }
                        (Some(ct), None, Some(cb)) => {
                            let c = Coord { x: 2 * ct.x - cb.x, y: 2 * ct.y - cb.y };
                            println!("[Ronde {round}] {a} = ({}, {}) terugberekend uit {name} en {b}", c.x, c.y);
                            map.insert(a.clone(), c);
                            progress = true;
                        }
                        _ => {}
                    }
                }
            }
        }

        if !progress {
            println!("\n--- Vastgelopen na ronde {round} ({} locaties bekend) ---", map.len());
            for (name, rule) in rules {
                let is_done = match rule {
                    Rule::At(_) => true,
                    Rule::Offset { from, .. } => map.contains_key(name) && map.contains_key(from),
                    Rule::Between(a, b) => {
                        map.contains_key(name) && map.contains_key(a) && map.contains_key(b)
                    }
                };
                if !is_done {
                    println!("Wachtend: {name} is {rule:?}");
                }
            }
            panic!("'{target}' nog niet gevonden.");
        }
    }
}