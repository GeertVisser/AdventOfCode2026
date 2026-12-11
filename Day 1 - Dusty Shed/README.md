# Day 1: Dusty Shed

## Kern van het probleem
We krijgen een lijst met container-ID's uit het magazijn van de kersttrein en moeten op basis van hoe vaak elk ID voorkomt de ontbrekende onderdelen identificeren:

- **Part 1:** Vind de **3 meest voorkomende** ID's in de lijst en vermenigvuldig ze met elkaar.
- **Part 2:** Vind de **3 minst voorkomende** ID's in de lijst en vermenigvuldig ze met elkaar.

## Onze oplossing

### Part 1: Frequentietelling met `HashMap` en sortering
1. Parseer elke regel van de input naar een geheel getal (`u64` / `i64`).
2. Tel met een `HashMap<u64, usize>` hoe vaak elk ID voorkomt (`*counts.entry(id).or_insert(0) += 1`).
3. Zet de `(id, count)`-paren om naar een `Vec`, sorteer aflopend op `count` (met `sort_by_key` of `sort_unstable_by`), pak de bovenste 3 met `.take(3)` en vermenigvuldig de ID's met `.product()`.

### Part 2: Omdraaien van de sorteerrichting
Met dezelfde `HashMap`-frequentietabel sorteren we de `(id, count)`-paren **oplopend** op `count` (in plaats van aflopend), pakken opnieuw de eerste 3 items met `.take(3)` en vermenigvuldigen hun ID's.

## Bevindingen & alternatieven
- **Gedeelde logica in `lib.rs`:** Omdat zowel Part 1 als Part 2 draait om dezelfde frequentietelling, kun je de `HashMap`-opbouw en het sorteren in één gedeelde functie onderbrengen die de top-$k$ of bottom-$k$ teruggeeft.
- **Alternatieve aanpak:** Voor zeer grote datasets kun je het volledig sorteren van de `Vec` ($O(U \log U)$) vermijden door met een vaste top-3 / bottom-3 buffer of een `BinaryHeap` in één pass ($O(U)$) de 3 hoogste en 3 laagste frequenties bij te houden.