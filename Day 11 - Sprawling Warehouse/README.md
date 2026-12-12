# Day 11: Sprawling Warehouse

Oplossing voor **Advent of Code 2026 – Day 11 (Sprawling Warehouse)** in Rust, met een strikte scheiding tussen het parsen van de assembly-instructies (`parser`) en de uitvoerings-/interval-logica (`engine`).

## Probleemstelling

In een gigantisch magazijn bij de Noordpool draait de logistieke software op een computer met één register: de accumulator (`acc`). Elk commando past `acc` aan met een verschuiving (`acc = acc + X`) of een spiegeling (`acc = X - acc`), optioneel voorzien van een voorwaarde (`if acc < Y` of `if acc > Y`).

* **Deel 1 (Voorwaartse executie):** Initialiseer `acc` op itemnummer `2026`, voer alle instructies van boven naar beneden uit en bepaal de resulterende waarde van `acc`.
* **Deel 2 (Achterwaartse interval-analyse):** Het programma blijkt andersom te werken: een `location ID` (elke mogelijke integer, ook negatief) gaat erin en levert het opgeslagen itemnummer op. Bepaal hoeveel verschillende `location ID`'s na uitvoering van het programma op itemnummer `2026` uitkomen.

## Aanpak & Architectuur

De crate is opgesplitst in twee losgekoppelde modules:

* **`src/parser.rs` (AST & Tekstverwerking):**
  * Vertaalt elke regel naar gestructureerde Rust-types (`Program`, `Instruction`, `Condition`, `Operand`, `BinOp` en `CmpOp`).
  * Volledig gescheiden van enige reken- of uitvoeringslogica.
* **`src/engine.rs` (VM & Interval-solver):**
  * **`execute_forward` (Part 1):** Loopt lineair door het programma en werkt het register bij op basis van de condities.
  * **`find_initial_acc_intervals` & `count_initial_acc_values` (Part 2):** Omdat het domein $(-\infty, +\infty)$ oneindig is en spiegelingen het aantal geldige paden exponentieel laten groeien (tot meer dan 207 biljoen oplossingen), werkt de solver **achterstevoren** vanaf `[2026, 2026]` met aaneengesloten **`Interval`s (`[lo, hi]`)**:
    1. **Pad A (instructie uitgevoerd):** Keert het hele interval in één keer om (`[lo - X, hi - X]` of `[X - hi, X - lo]`) en snijdt het af op het geldige gebied van de `if`-voorwaarde.
    2. **Pad B (instructie overgeslagen):** Behoudt het deel van het interval waarvoor de `if`-voorwaarde onwaar was.
    3. **Samenvoegen (`merge_intervals`):** Voegt overlappende en aangrenzende intervallen na elke stap samen, waardoor zowel geheugengebruik als rekentijd minimaal blijven.

## Resultaten

| Onderdeel | Voorbeeld (`2026`) | Puzzle Input (`2026`) |
| :--- | :---: | :---: |
| **Part 1** | `3545` | `27248337` |
| **Part 2** | `40` | `207873533846238` |

## Uitvoeren

Plaats je puzzelinput in `Day 11 - Sprawling Warehouse/PuzzleInput.txt` en draai vanuit de root van de workspace:

```bash
# Unit tests draaien (voorbeeld voor Part 1 & Part 2)
cargo test -p day11

# Part 1 uitvoeren
cargo run --release -p day11 --bin part1

# Part 2 uitvoeren
cargo run --release -p day11 --bin part2