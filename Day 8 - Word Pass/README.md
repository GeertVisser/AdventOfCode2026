# Day 8 — Word Pass (`day08`)

Oplossing voor **Day 8 (Part 1)** van Advent of Code 2026 in Rust.

---

## Aanpak & Algoritme (Part 1)

1. **Input parsen (`parse_input`):**
   Leest `Seed`, `Password start` en `Password length` in vanuit `PuzzleInput.txt` naar een `Input<'a>`-struct.
2. **String opbouwen (`solve` / `solve_with_log`):**
   * Start met `current = seed`.
   * In elke stap $N$ ($N = 1, 2, 3, \dots$) worden vanaf de $N$-de letter (0-based index `N - 1`) precies `N` tekens gelezen, omgekeerd en achteraan `current` toegevoegd (`current.push_str(...)`).
   * De lus stopt zodra de totale lengte van `current` groot genoeg is om het volledige wachtwoord te bevatten (`(password_start - 1) + password_length`).
3. **Wachtwoord uitlezen:**
   * Omdat `Password start` in de opgave **1-based** is, wordt het wachtwoord uitgelezen op slice `(password_start - 1)..(password_start - 1 + password_length)`.
4. **Debug-visualisatie:**
   * `solve_with_log(&input, true)` print per stap de huidige string, de gelezen bronletters (`^`) en de toegevoegde omgekeerde letters (`v`).

---

## Uitvoeren & Testen

Zorg dat `PuzzleInput.txt` in deze map staat met het volgende formaat:

```text
Seed: <jouw_seed>
Password start: <startpositie>
Password length: <lengte>
```

### Part 1 draaien

```bash
cargo run --release -p day08 --bin part1
```

### Unit test & stap-voor-stap visualisatie

```bash
# Test met het voorbeeldscenario (Seed: abcde -> dceacbed)
cargo test -p day08 -- --nocapture
```