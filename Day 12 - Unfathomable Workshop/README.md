# Day 12: Unfathomable Workshop

## Puzzeloverzicht
De werkplaats van de Kerstman is opgebouwd uit **36 kamertypes** van elk $19 \times 19$ vakjes. Elke kamer kan in twee modi worden ingezet:
- **Recursive mode:** een $19 \times 19$-sjabloon dat verwijst naar sub-kamertypes.
- **Mundane mode:** een fysieke $19 \times 19$-tegel met muren (`#`), vloer (`.`) en precies één deuropening aan elke zijde (Noord, Oost, Zuid, West).

Na **8 recursieve expansies** vanuit hoofdkamer `T` en een laatste *mundane deployment* ontstaat een virtueel doolhof van $19^{10} \times 19^{10}$ ($\approx 6{,}13 \times 10^{12} \times 6{,}13 \times 10^{12}$) vakjes.

## Aanpak & Architectuur
Omdat het volledig uitschrijven van de kaart niet in het werkgeheugen past, wordt het probleem **bottom-up hiërarchisch** opgelost:

1. **`parser.rs`:** Parset de schematic (1 header + 2 grids per kamer) naar `RoomDef`-structuren.
2. **`grid.rs`:** Ondersteunt on-the-fly coördinaat-lookups (`is_wall`) en ASCII-rendering op willekeurige diepte zonder het volledige grid op te slaan.
3. **`solver.rs` (Bottom-Up DP + Dijkstra):**
   - **Niveau 0 (Mundane):** Berekent per kamertype met BFS een $4 \times 4$-afstandsmatrix (`DoorMatrix`) tussen de 4 buitenste deuropeningen.
   - **Niveau $k \rightarrow k+1$:** Berekent voor elke kamer de nieuwe $4 \times 4$-deurmatrix op basis van de $19 \times 19$ sub-kamers van niveau $k$ met behulp van `common::pathfinding::dijkstra_all`.
   - **Eindresultaat:** Na 9 keer optillen (initiële recursive deployment van `T` + 8 expansies) geeft `matrix[West][East]` direct het minimum aantal stappen van de linkerkolom naar de rechterkolom.

## Uitvoeren
```powershell
cargo test -p day12
cargo run --release -p day12 --bin part1
