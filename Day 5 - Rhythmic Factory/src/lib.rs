/// Bepaalt de minimale instructielengte `p` (1..=barcode.len()) die `barcode` kan produceren.
pub fn min_instructions(barcode: &str) -> usize {
    let bytes = barcode.as_bytes();
    let n = bytes.len();

    'period: for p in 1..=n {
        for offset in 0..p {
            let mut seen: Option<u8> = None;
            let mut idx = offset;

            while idx < n {
                let ch = bytes[idx];
                if ch != b'?' {
                    match seen {
                        None => seen = Some(ch),
                        Some(prev) if prev != ch => continue 'period,
                        _ => {}
                    }
                }
                idx += p;
            }
        }
        return p;
    }

    n
}

/// Telt de minimale instructielengtes van alle barcodes in de input bij elkaar op.
pub fn total_min_instructions(input: &str) -> usize {
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(min_instructions)
        .sum()
}