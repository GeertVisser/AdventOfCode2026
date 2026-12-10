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

fn gcd(mut a: i128, mut b: i128) -> i128 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = b;
        b = a % b;
        a = t;
    }
    a
}

fn simplify_row(row: &mut [i128]) {
    let g = row.iter().copied().fold(0, gcd);
    if g > 1 {
        for v in row.iter_mut() {
            *v /= g;
        }
    }
    if let Some(&first_nz) = row.iter().find(|&&v| v != 0) {
        if first_nz < 0 {
            for v in row.iter_mut() {
                *v = -*v;
            }
        }
    }
}

/// Lost een 1D lineair vergelijkingssysteem (Ax = b) exact op met gehele Gauss-Jordan eliminatie
/// en geeft de waarde van kolom `target_col` terug.
fn solve_1d(mut matrix: Vec<Vec<i128>>, num_vars: usize, target_col: usize) -> i64 {
    let m = matrix.len();
    let mut pivot_row = 0;

    for col in 0..num_vars {
        let Some(sel) = (pivot_row..m).find(|&r| matrix[r][col] != 0) else {
            continue;
        };
        matrix.swap(pivot_row, sel);
        simplify_row(&mut matrix[pivot_row]);

        let p_val = matrix[pivot_row][col];

        for r in 0..m {
            if r == pivot_row || matrix[r][col] == 0 {
                continue;
            }
            let factor = matrix[r][col];
            for c in 0..=num_vars {
                matrix[r][c] = matrix[r][c] * p_val - matrix[pivot_row][c] * factor;
            }
            simplify_row(&mut matrix[r]);
        }

        pivot_row += 1;
        if pivot_row == m {
            break;
        }
    }

    for row in &matrix {
        if row[target_col] != 0 {
            let other_nonzero = (0..num_vars).any(|c| c != target_col && row[c] != 0);
            if !other_nonzero {
                assert_eq!(
                    row[num_vars] % row[target_col],
                    0,
                    "Geen gehele oplossing voor doelvariabele"
                );
                return (row[num_vars] / row[target_col]) as i64;
            }
        }
    }

    panic!("Doelvariabele is onderbepaald (niet uniek op te lossen)");
}

/// Berekent de exacte `(x, y)`-coördinaten van `target` via Gauss-Jordan eliminatie.
pub fn resolve_target(target: &str, rules: &[(String, Rule)]) -> Coord {
    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut get_id = |name: &str| -> usize {
        let next = ids.len();
        *ids.entry(name.to_string()).or_insert(next)
    };

    for (name, rule) in rules {
        get_id(name);
        match rule {
            Rule::At(_) => {}
            Rule::Offset { from, .. } => {
                get_id(from);
            }
            Rule::Between(a, b) => {
                get_id(a);
                get_id(b);
            }
        }
    }

    let target_col = *ids
        .get(target)
        .unwrap_or_else(|| panic!("Onbekende doellocatie: {target}"));
    let n = ids.len();

    let mut mat_x = Vec::with_capacity(rules.len());
    let mut mat_y = Vec::with_capacity(rules.len());

    for (name, rule) in rules {
        let mut rx = vec![0i128; n + 1];
        let mut ry = vec![0i128; n + 1];
        let i_name = ids[name];

        match rule {
            Rule::At(c) => {
                rx[i_name] = 1;
                rx[n] = c.x as i128;
                ry[i_name] = 1;
                ry[n] = c.y as i128;
            }
            Rule::Offset { dx, dy, from } => {
                let i_from = ids[from];
                rx[i_name] = 1;
                rx[i_from] = -1;
                rx[n] = *dx as i128;

                ry[i_name] = 1;
                ry[i_from] = -1;
                ry[n] = *dy as i128;
            }
            Rule::Between(a, b) => {
                let ia = ids[a];
                let ib = ids[b];
                rx[i_name] = 2;
                rx[ia] = -1;
                rx[ib] = -1;

                ry[i_name] = 2;
                ry[ia] = -1;
                ry[ib] = -1;
            }
        }

        mat_x.push(rx);
        mat_y.push(ry);
    }

    Coord {
        x: solve_1d(mat_x, n, target_col),
        y: solve_1d(mat_y, n, target_col),
    }
}