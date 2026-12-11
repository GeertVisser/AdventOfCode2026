pub struct Input<'a> {
    pub seed: &'a str,
    pub password_start: usize,
    pub password_length: usize,
}

pub fn solve(input: &Input) -> String {
    solve_with_log(input, false)
}

pub fn solve_with_log(input: &Input, debug: bool) -> String {
    let mut current = input.seed.to_string();
    let start_idx = input.password_start - 1;
    let target_len = start_idx + input.password_length;

    let mut start = 0;
    let mut len = 1;
    let mut step = 1;

    while current.len() < target_len {
        let before = current.clone();
        let chunk = &before[start..start + len];
        let reversed: String = chunk.chars().rev().collect();
        current.push_str(&reversed);

        if debug {
            let gap = before.len() - (start + len);
            let markers = format!(
                "{}{}{}{}",
                " ".repeat(start),
                "^".repeat(len),
                " ".repeat(gap),
                "v".repeat(len),
            );

            println!("Step {step}:");
            println!("{before}");
            println!("{markers}");
            println!("{current}\n");
        }

        start += 1;
        len += 1;
        step += 1;
    }

    current[start_idx..target_len].to_string()
}

pub fn solve_part2(input: &Input) -> String {
    let seed = input.seed.as_bytes();
    let seed_len = seed.len() as u128;
    let start_idx = (input.password_start as u128) - 1;
    let password_len = input.password_length as u128;

    (0..password_len)
        .map(|i| {
            let mut idx = start_idx + i;

            // 1. Bepaal de kleinste stap k waarbij de stringlengte > idx is
            let mut step: u128 = 0;
            let mut len: u128 = seed_len;
            while len <= idx {
                step += 1;
                len += step;
            }

            // 2. Traceer idx terug van stap `step` naar 1
            while step >= 1 {
                let prev_len = len - step;
                if idx >= prev_len {
                    let offset = idx - prev_len;
                    idx = (step - 1) + (step - 1 - offset);
                }
                len = prev_len;
                step -= 1;
            }

            seed[idx as usize] as char
        })
        .collect()
}

pub fn parse_input(raw: &str) -> Input<'_> {
    let mut lines = raw.lines();
    let mut next_val = |prefix: &str| {
        lines
            .next()
            .unwrap()
            .strip_prefix(prefix)
            .unwrap()
            .trim()
    };

    Input {
        seed: next_val("Seed: "),
        password_start: next_val("Password start: ").parse().unwrap(),
        password_length: next_val("Password length: ").parse().unwrap(),
    }
}