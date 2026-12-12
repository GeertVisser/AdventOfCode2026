# `common` — Gedeelde Advent of Code 2026 Library

Herbruikbare bouwstenen voor I/O, logging, grid-visualisatie en graaf-/grid-algoritmes binnen de `AdventOfCode2026` workspace.

## Overzicht van modules

| Module / Export | Beschrijving |
| :--- | :--- |
| `read_trimmed` / `log_kv` | Hulpfuncties voor het inlezen van puzzelinput en het netjes loggen van uitkomsten. |
| `flood_fill` | Generieke Breadth-First Search (`flood_fill` en `connected_components`) voor grids en grafen. |
| `svg` | Generieke SVG-renderer (`SvgGrid`, `SvgCell`, `GridDirections`) voor visuele debugging en oplossingsplaatjes. |

---

## I/O & Logging (`common`)

* **`read_trimmed(path)`** — Leest een tekstbestand in en verwijdert omliggende witruimte.
* **`log_kv(label, value)`** — Print een sleutel-waardepaar netjes uitgelijnd naar de console.

---

## Flood Fill (`common::flood_fill`)

Werkt met elk coördinaat- of knooppunttype (`T: Eq + Hash + Clone`) door een closure mee te geven die de geldige buren oplevert.

### `flood_fill(start, neighbors) -> HashSet<T>`

Verzamelt alle bereikbare posities vanaf `start`:

```rust
use common::flood_fill;

let region = flood_fill(start_coord, |&coord| {
    // Geef alle geldige, betreedbare buren terug
    neighbors_of(coord)
});
```

### `connected_components(candidates, neighbors) -> Vec<HashSet<T>>`

Groepeert een verzameling posities in losse samenhangende eilandjes (regio's):

```rust
use common::connected_components;

let islands = connected_components(damaged_cells, |&coord| {
    damaged_neighbors_of(coord)
});
```

---

## SVG Grid Visualisatie (`common::svg`)

Rendert een 2D-grid naar een SVG-bestand. Elk vakje (`SvgCell`) kan een achtergrondkleur met dekking krijgen (`SvgCell::filled`) of spoorverbindingen in vier richtingen tekenen (`SvgCell::from_directions`).

```rust
use common::{GridDirections, SvgCell, SvgGrid};

let mut svg = SvgGrid::new(width, height, 12);
svg.set(row, col, SvgCell::filled("#45475a", 1.0));
svg.save_to_file("output.svg")?;
```