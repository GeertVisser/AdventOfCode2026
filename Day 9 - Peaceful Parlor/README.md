# Day 9: Peaceful Parlor (`day09`)

Oplossing voor Dag 9 van Advent of Code 2026: het herstellen van een beschadigd spoornetwerk op een 140×140-grid zodat er één enkele gesloten lus ontstaat.

## Aanpak

De oplossing is opgebouwd in twee lagen op `Grid` (`src/lib.rs`):

1. **Part 1 — Constraint Propagation (`Grid::deduce`)**
   * Elk beschadigd vakje (`.`) kijkt naar zijn vier buren (`Up`, `Right`, `Down`, `Left`) en bepaalt per richting of een verbinding `Must`, `Forbidden` of `Unknown` is.
   * Zodra een vakje exact `2x Must` of `2x Forbidden` heeft, ligt de tegel (`|`, `-`, `F`, `7`, `L`, `J`) vast (`Tile::from_statuses`).
   * Dit herhaalt zich in passes totdat geen enkel vakje nog eenduidig af te leiden is (18 passes op de puzzelinput; 11.336 van de 13.225 vakjes opgelost).

2. **Part 2 — Eilandjes & Backtracking (`Grid::solve_part2`)**
   * Na `deduce()` worden de overgebleven `.`-vakjes met `common::connected_components` opgedeeld in losse, geïsoleerde eilandjes (`damaged_islands`) en gesorteerd van klein naar groot.
   * Per eilandje kiest de solver het vakje met de minste geldige tegelopties, probeert een kandidaat en draait lokaal `deduce_cells(&island)`.
   * Met `common::flood_fill` (`is_island_consistent`) wordt na elke keuze gecontroleerd dat er geen tegenspraak of voortijdig gesloten mini-lus ontstaat, en aan het eind dat alle spoorvakjes samen één enkele lus vormen.

## Uitvoeren & Testen

Vanuit de root van de workspace:

```powershell
# Unit tests (voorbeelden uit Part 1 en Part 2)
cargo test -p day09

# Part 1 uitvoeren (genereert ook grid_part1.svg)
cargo run --release -p day09 --bin part1

# Part 2 uitvoeren (genereert ook grid_part2.svg)
cargo run --release -p day09 --bin part2
```

## Bestanden

* `src/lib.rs` — Datastructuren (`Grid`, `Tile`, `Coord`, `Position`), deductie-engine, Part 2 solver, SVG-export en unit tests.
* `src/part1.rs` — Binary voor Part 1 (`Total Print time` na globale deductie).
* `src/part2.rs` — Binary voor Part 2 (`Total Print time` voor de volledige gesloten lus).
* `PuzzleInput.txt` — Puzzelinput (140×140 grid).