use std::collections::HashSet;

pub fn op_append(val: u64, a: u64) -> u64 {
    if val == 0 {
        a
    } else {
        format!("{val}{a}").parse().unwrap()
    }
}

pub fn op_multiply(val: u64, a: u64) -> u64 {
    val * a
}

pub fn op_divide(val: u64, a: u64) -> u64 {
    val / a
}

pub fn op_replace(val: u64, from: u64, to: u64) -> u64 {
    val.to_string()
        .replace(&from.to_string(), &to.to_string())
        .parse()
        .unwrap_or(0)
}

pub fn op_oct(val: u64) -> u64 {
    format!("{val:o}").parse().unwrap()
}

pub fn op_bksp(val: u64) -> u64 {
    val / 10
}

#[derive(Debug, Clone, Copy)]
pub enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace { from: u64, to: u64 },
    Oct,
    Bksp,
}

impl Button {
    pub fn parse(token: &str) -> Self {
        let inner = token
            .trim()
            .trim_start_matches('[')
            .trim_end_matches(']')
            .trim();

        if inner == "oct" {
            Self::Oct
        } else if inner == "bksp" {
            Self::Bksp
        } else if let Some((a, b)) = inner.split_once("->") {
            Self::Replace {
                from: a.trim().parse().unwrap(),
                to: b.trim().parse().unwrap(),
            }
        } else if let Some(rest) = inner.strip_prefix('*') {
            Self::Multiply(rest.trim().parse().unwrap())
        } else if let Some(rest) = inner.strip_prefix('/') {
            Self::Divide(rest.trim().parse().unwrap())
        } else {
            Self::Append(inner.parse().unwrap())
        }
    }

    pub fn press(&self, val: u64) -> u64 {
        match *self {
            Button::Append(a) => op_append(val, a),
            Button::Multiply(a) => op_multiply(val, a),
            Button::Divide(a) => op_divide(val, a),
            Button::Replace { from, to } => op_replace(val, from, to),
            Button::Oct => op_oct(val),
            Button::Bksp => op_bksp(val),
        }
    }
}

pub fn parse_buttons(input: &str) -> Vec<Button> {
    input
        .split(']')
        .map(str::trim)
        .filter(|token| !token.is_empty())
        .map(Button::parse)
        .collect()
}

pub fn sum_reachable(input: &str, max_presses: usize) -> u64 {
    let buttons = parse_buttons(input);

    let mut all_reached = HashSet::from([0_u64]);
    let mut current_layer = vec![0_u64];

    for _step in 0..max_presses {
        let mut next_layer = HashSet::new();
        for &val in &current_layer {
            for btn in &buttons {
                let next_val = btn.press(val);
                if all_reached.insert(next_val) {
                    next_layer.insert(next_val);
                }
            }
        }
        current_layer = next_layer.into_iter().collect();
    }

    all_reached.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_individual_operations() {
        assert_eq!(op_append(0, 3), 3);
        assert_eq!(op_append(3, 3), 33);
        assert_eq!(op_multiply(0, 11), 0);
        assert_eq!(op_multiply(123, 11), 1353);
        assert_eq!(op_divide(118, 7), 16);
        assert_eq!(op_divide(16, 7), 2);
        assert_eq!(op_replace(101, 1, 8), 808);
        assert_eq!(op_replace(0, 0, 8), 8);
        assert_eq!(op_oct(123), 173);
        assert_eq!(op_oct(173), 255);
        assert_eq!(op_bksp(26), 2);
        assert_eq!(op_bksp(2), 0);
        assert_eq!(op_bksp(0), 0);
    }
}

pub fn sum_all_reachable_4_digits(input: &str) -> u64 {
    let buttons = parse_buttons(input);

    let mut all_reached = HashSet::from([0_u64]);
    let mut current_layer = vec![0_u64];

    while !current_layer.is_empty() {
        let mut next_layer = HashSet::new();
        for &val in &current_layer {
            for btn in &buttons {
                let next_val = btn.press(val);
                if next_val <= 9999 && all_reached.insert(next_val) {
                    next_layer.insert(next_val);
                }
            }
        }
        current_layer = next_layer.into_iter().collect();
    }

    all_reached.iter().sum()
}