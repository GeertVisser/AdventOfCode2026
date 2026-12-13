pub mod flood_fill;
pub mod svg;
pub mod pathfinding;

pub use flood_fill::{bfs_paths, connected_components, flood_fill};
pub use svg::{GridDirections, SvgCell, SvgGrid};

use std::collections::BTreeMap;
use std::fmt::Display;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::Path;
use std::str::FromStr;

/// Leest een bestand regel voor regel, trimt witruimte en parst elke geldige waarde naar `T`.
pub fn parse_values<T, P>(path: P) -> io::Result<Vec<T>>
where
    T: FromStr,
    P: AsRef<Path>,
{
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut values = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if let Ok(val) = trimmed.parse::<T>() {
            values.push(val);
        }
    }

    Ok(values)
}

/// Leest een bestand volledig in als een getrimde `String`.
pub fn read_trimmed<P>(path: P) -> io::Result<String>
where
    P: AsRef<Path>,
{
    let content = fs::read_to_string(path)?;
    Ok(content.trim().to_string())
}

/// Telt hoe vaak elke waarde voorkomt in een slice en geeft een gesorteerde `BTreeMap` terug.
pub fn count_occurrences<T>(items: &[T]) -> BTreeMap<T, u32>
where
    T: Ord + Copy,
{
    let mut counts = BTreeMap::new();
    for &item in items {
        *counts.entry(item).or_insert(0) += 1;
    }
    counts
}

/// Geeft `(sleutel, count)` terug, gesorteerd aflopend op `count` en bij gelijke counts oplopend op sleutel.
pub fn sort_counts_desc<T>(counts: &BTreeMap<T, u32>) -> Vec<(T, u32)>
where
    T: Ord + Copy,
{
    let mut sorted: Vec<(T, u32)> = counts.iter().map(|(&k, &v)| (k, v)).collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    sorted
}

/// Print `(sleutel, count)` aflopend op `count` en bij gelijke counts oplopend op sleutel.
pub fn log_counts_desc<T>(counts: &BTreeMap<T, u32>) -> io::Result<()>
where
    T: Ord + Copy + Display,
{
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());

    for (key, count) in sort_counts_desc(counts) {
        writeln!(out, "{key}: {count}")?;
    }

    out.flush()
}

/// Logt een willekeurig `(label, waarde)`-paar naar stdout.
pub fn log_kv<K, V>(key: K, value: V) -> io::Result<()>
where
    K: Display,
    V: Display,
{
    writeln!(io::stdout(), "{key}: {value}")
}