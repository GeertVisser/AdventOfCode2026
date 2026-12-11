# Advent of Code 2026

Oplossingen voor [Advent of Code 2026](https://adventofcode.com/) geschreven in **Rust** *(with help from AI)*, opgezet als een modulaire Cargo-workspace met een gedeelde hulpfunctie-library (`common`) en losse binaries per puzzeldeel.

---

## Projectstructuur

```text
AdventOfCode2026/
├── Cargo.toml                  # Workspace-configuratie
├── common/                     # Gedeelde hulpfuncties (I/O, parsing, logging, tellen)
│   └── src/lib.rs
└── Day 8 - Word Pass/          # Dag 8 crate (`day08`)
    ├── Cargo.toml
    ├── README.md
    └── src/
        ├── lib.rs              # Parser, oplosalgoritme, logging & unit tests
        └── part1.rs            # Binary voor Part 1
```

> **Let op:** Persoonlijke puzzelinputs (`PuzzleInput.txt`) en build-artefacten zijn uitgesloten via `.gitignore`.

---

## Uitvoeren & Testen

```bash
# Specifieke dag en onderdeel draaien (debug of --release)
cargo run -p day08 --bin part1
cargo run --release -p day08 --bin part1

# Unit tests draaien
cargo test -p day08
```

---

## Git & Workspace-beheer

### Wijzigingen committen en pushen

```bash
git status
git add .
git commit -m "message"
git push
```

### `.gitignore` aanvullen (PowerShell)

```powershell
Add-Content .gitignore "`n/target/`n**/debug/`n**/PuzzleInput.txt"
```