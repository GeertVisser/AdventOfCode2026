# Day 10: Icy Expanse

Oplossing voor **Advent of Code 2026 – Day 10 (Icy Expanse)** in Rust, inclusief SVG-visualisaties van de routes per regio.

## Probleemstelling

Op een bevroren meer moeten groepen robots (`@`) langs paden (`.`) en om tijdkristallen (`#`) heen naar hun eigen veilige shelter (`S`) worden genavigeerd. De kaart bestaat uit meerdere onafhankelijke regio's, gescheiden door lege regels.

* **Deel 1 (Individuele instructies):** Elke robot kan afzonderlijk een stap omhoog, omlaag, naar links of naar rechts krijgen. Bereken per regio het minimale aantal instructies om alle robots in een shelter te krijgen en vermenigvuldig deze aantallen met elkaar.
* **Deel 2 (Broadcast-modus):** Elke instructie wordt synchroon naar *alle* robots in een regio tegelijk verstuurd. Kan een robot een kant niet op door een kristal (`#`), dan blijft alleen die robot staan. Robots die al in een shelter staan bewegen nog steeds mee als er een geldige stap in die richting is — iedereen moet dus *tegelijkertijd* op een shelter eindigen.

## Aanpak & Architectuur

* **`common::bfs_paths`:** Gebruikt in Deel 1 om per robot de kortste route naar zijn shelter te bepalen en te verzamelen in `RegionAnalysis`.
* **A\* + Bucket Queue (`Region::solve_part2`):** Omdat regio's tot 12 robots tegelijk bevatten, explodeert een gewone BFS in geheugen en rekentijd. De solver gebruikt:
  1. Een **multi-source reverse BFS** vanaf alle shelters voor een exacte ondergrens-heuristiek ($\max_i d(\text{robot}_i, S)$).
  2. Een **voorberekende overgangstabel** (`step_table`) zodat richtingsstappen $O(1)$ zijn.
  3. **Stack-gealloceerde states (`[u16; 16]`)** gecombineerd met een **Bucket Queue** voor $O(1)$ A\*-operaties zonder heap-allocaties.
* **SVG-visualisatie (`common::SvgGrid`):** Beide binaries exporteren voor elke regio een visuele weergave (`region_<n>_part1.svg` en `region_<n>_part2.svg`) van het doolhof en de bezochte paden.

## Resultaten

| Onderdeel | Voorbeeld | Puzzle Input |
| :--- | :---: | :---: |
| **Part 1** | `48384` (`28 × 36 × 48`) | `36759011328` |
| **Part 2** | `11424` (`21 × 16 × 34`) | `787802400` |

## Uitvoeren

Plaats je puzzelinput in `Day 10 - Icy Expanse/PuzzleInput.txt` en draai vanuit de root van de workspace:

```bash
# Unit tests draaien (alle 3 voorbeeldregio's voor Part 1 & Part 2)
cargo test -p day10

# Part 1 uitvoeren + SVG's genereren
cargo run --release -p day10 --bin part1

# Part 2 uitvoeren + SVG's genereren
cargo run --release -p day10 --bin part2