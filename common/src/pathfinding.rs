use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::hash::Hash;

/// Wrapper zodat `BinaryHeap` (standaard een max-heap) als min-heap werkt
/// op basis van `cost`, zonder dat `N` zelf `Ord` hoeft te implementeren.
struct State<N> {
    cost: u64,
    node: N,
}

impl<N> PartialEq for State<N> {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost
    }
}

impl<N> Eq for State<N> {}

impl<N> PartialOrd for State<N> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<N> Ord for State<N> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Omgekeerde volgorde zodat de laagste kosten bovenaan de BinaryHeap liggen
        Reverse(self.cost).cmp(&Reverse(other.cost))
    }
}

/// Berekent de kortste afstanden vanaf één of meerdere startknooppunten (met initiële kosten)
/// naar alle bereikbare knooppunten via Dijkstra's algoritme.
pub fn dijkstra_all<N, F, I>(starts: impl IntoIterator<Item = (N, u64)>, mut neighbors: F) -> HashMap<N, u64>
where
    N: Eq + Hash + Clone,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = (N, u64)>,
{
    let mut best: HashMap<N, u64> = HashMap::new();
    let mut heap = BinaryHeap::new();

    for (start, cost) in starts {
        let entry = best.entry(start.clone()).or_insert(u64::MAX);
        if cost < *entry {
            *entry = cost;
            heap.push(State { cost, node: start });
        }
    }

    while let Some(State { cost, node }) = heap.pop() {
        if cost > *best.get(&node).unwrap_or(&u64::MAX) {
            continue;
        }

        for (next_node, edge_cost) in neighbors(&node) {
            let next_cost = cost.saturating_add(edge_cost);
            let entry = best.entry(next_node.clone()).or_insert(u64::MAX);
            if next_cost < *entry {
                *entry = next_cost;
                heap.push(State {
                    cost: next_cost,
                    node: next_node,
                });
            }
        }
    }

    best
}

/// Zoekt de kortste afstand van één of meerdere startknooppunten naar het eerste knooppunt
/// dat voldoet aan `is_goal`. Stopt direct zodra het doel bereikt is.
pub fn dijkstra_shortest<N, F, I, G>(
    starts: impl IntoIterator<Item = (N, u64)>,
    mut neighbors: F,
    mut is_goal: G,
) -> Option<u64>
where
    N: Eq + Hash + Clone,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = (N, u64)>,
    G: FnMut(&N) -> bool,
{
    let mut best: HashMap<N, u64> = HashMap::new();
    let mut heap = BinaryHeap::new();

    for (start, cost) in starts {
        let entry = best.entry(start.clone()).or_insert(u64::MAX);
        if cost < *entry {
            *entry = cost;
            heap.push(State { cost, node: start });
        }
    }

    while let Some(State { cost, node }) = heap.pop() {
        if is_goal(&node) {
            return Some(cost);
        }

        if cost > *best.get(&node).unwrap_or(&u64::MAX) {
            continue;
        }

        for (next_node, edge_cost) in neighbors(&node) {
            let next_cost = cost.saturating_add(edge_cost);
            let entry = best.entry(next_node.clone()).or_insert(u64::MAX);
            if next_cost < *entry {
                *entry = next_cost;
                heap.push(State {
                    cost: next_cost,
                    node: next_node,
                });
            }
        }
    }

    None
}

/// Zoekt het kortste pad én de totale kosten van `starts` naar het eerste knooppunt
/// dat voldoet aan `is_goal`. Geeft `Some((totale_kosten, pad))` terug.
pub fn dijkstra_shortest_path<N, F, I, G>(
    starts: impl IntoIterator<Item = (N, u64)>,
    mut neighbors: F,
    mut is_goal: G,
) -> Option<(u64, Vec<N>)>
where
    N: Eq + Hash + Clone,
    F: FnMut(&N) -> I,
    I: IntoIterator<Item = (N, u64)>,
    G: FnMut(&N) -> bool,
{
    let mut best: HashMap<N, u64> = HashMap::new();
    let mut parent: HashMap<N, N> = HashMap::new();
    let mut heap = BinaryHeap::new();

    for (start, cost) in starts {
        let entry = best.entry(start.clone()).or_insert(u64::MAX);
        if cost < *entry {
            *entry = cost;
            heap.push(State { cost, node: start });
        }
    }

    while let Some(State { cost, node }) = heap.pop() {
        if is_goal(&node) {
            let mut path = vec![node.clone()];
            let mut curr = &node;
            while let Some(prev) = parent.get(curr) {
                path.push(prev.clone());
                curr = prev;
            }
            path.reverse();
            return Some((cost, path));
        }

        if cost > *best.get(&node).unwrap_or(&u64::MAX) {
            continue;
        }

        for (next_node, edge_cost) in neighbors(&node) {
            let next_cost = cost.saturating_add(edge_cost);
            let entry = best.entry(next_node.clone()).or_insert(u64::MAX);
            if next_cost < *entry {
                *entry = next_cost;
                parent.insert(next_node.clone(), node.clone());
                heap.push(State {
                    cost: next_cost,
                    node: next_node,
                });
            }
        }
    }

    None
}