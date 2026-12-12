use std::collections::{HashSet, VecDeque};
use std::hash::Hash;

/// Doorzoekt alle bereikbare posities vanaf `start`.
/// `neighbors` geeft voor een positie alle aangrenzende posities die je mag betreden.
pub fn flood_fill<T, F, I>(start: T, mut neighbors: F) -> HashSet<T>
where
    T: Eq + Hash + Clone,
    F: FnMut(&T) -> I,
    I: IntoIterator<Item = T>,
{
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();

    visited.insert(start.clone());
    queue.push_back(start);

    while let Some(current) = queue.pop_front() {
        for next in neighbors(&current) {
            if visited.insert(next.clone()) {
                queue.push_back(next);
            }
        }
    }

    visited
}

/// Groepeert een verzameling kandidaten in losse samenhangende regio's (eilandjes).
pub fn connected_components<T, C, F, I>(candidates: C, mut neighbors: F) -> Vec<HashSet<T>>
where
    T: Eq + Hash + Clone,
    C: IntoIterator<Item = T>,
    F: FnMut(&T) -> I,
    I: IntoIterator<Item = T>,
{
    let mut seen = HashSet::new();
    let mut components = Vec::new();

    for start in candidates {
        if !seen.contains(&start) {
            let component = flood_fill(start, &mut neighbors);
            seen.extend(component.iter().cloned());
            components.push(component);
        }
    }

    components
}