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

pub fn parse_rules(input: &str) -> HashMap<String, Rule> {
    let mut rules = HashMap::new();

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

        rules.insert(target, rule);
    }

    rules
}

/// Begint bij `target` (bijv. "SHOVEL") en berekent alleen de benodigde locaties
/// via een iteratieve werkstapel + HashMap.
pub fn resolve_target(target: &str, rules: &HashMap<String, Rule>) -> Coord {
    let mut map: HashMap<String, Coord> = HashMap::new();
    let mut todo: Vec<&str> = vec![target];

    while let Some(&current) = todo.last() {
        if map.contains_key(current) {
            todo.pop();
            continue;
        }

        let rule = rules
            .get(current)
            .unwrap_or_else(|| panic!("Onbekende locatie: {current}"));

        match rule {
            Rule::At(coord) => {
                map.insert(current.to_string(), *coord);
                todo.pop();
            }

            Rule::Offset { dx, dy, from } => {
                if let Some(&base) = map.get(from.as_str()) {
                    map.insert(
                        current.to_string(),
                        Coord {
                            x: base.x + dx,
                            y: base.y + dy,
                        },
                    );
                    todo.pop();
                } else {
                    todo.push(from.as_str());
                }
            }

            Rule::Between(a, b) => {
                let ca = map.get(a.as_str()).copied();
                let cb = map.get(b.as_str()).copied();

                match (ca, cb) {
                    (Some(ca), Some(cb)) => {
                        map.insert(
                            current.to_string(),
                            Coord {
                                x: (ca.x + cb.x) / 2,
                                y: (ca.y + cb.y) / 2,
                            },
                        );
                        todo.pop();
                    }
                    _ => {
                        if ca.is_none() {
                            todo.push(a.as_str());
                        }
                        if cb.is_none() {
                            todo.push(b.as_str());
                        }
                    }
                }
            }
        }
    }

    map[target]
}