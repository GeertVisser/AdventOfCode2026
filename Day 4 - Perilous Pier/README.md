# Day 4: Perilous Pier

## Kern van het probleem
We krijgen beschadigde barcodes op zeecontainers met bekende kleurcodes (`r`, `o`, `y`, `g`, `b`, `v`) en onleesbare plekken (`?`). Een barcodeprinter herhaalt een reeks instructies van lengte $p$ cyclisch tot de gewenste lengte $N$ is bereikt. We zoeken telkens de kortste mogelijke periode $p \ge 1$ die alle bekende tekens op de juiste positie matcht:

- **Part 1:** Bepaal de minimale instructielengte $p$ voor elke afzonderlijke regel en tel alle uitkomsten bij elkaar op.
- **Part 2:** Voeg alle regels zonder witregels/newlines samen tot één grote barcode en bepaal de minimale instructielengte $p$ voor het geheel.

## Onze oplossing

### Part 1: Kortste geldige periode per regel
1. Zet elke barcode om naar bytes (`as_bytes()`) van lengte $N$.
2. Test kandidaat-periodes $p$ oplopend van `1` tot en met $N$:
   - Controleer voor elke positie $i \in [p, N)$ of `s[i]` overeenkomt met `s[i % p]`, waarbij een `'?'` op één van beide posities geen conflict oplevert — oftewel: alle bekende karakters in dezelfde restklasse $i \bmod p$ moeten aan elkaar gelijk zijn.
   - Zodra een periode $p$ voor de hele reeks geldig is, return je direct $p$ (gegarandeerd minimaal).
3. Sommeer de minimale periode over alle regels.

### Part 2: Eén aaneengesloten barcode met dezelfde periodecheck
1. Filter alle witruimte/newlines uit de input (`input.chars().filter(|c| !c.is_whitespace())`) tot één aaneengesloten byte-slice.
2. Pas exact dezelfde `shortest_period`-functie uit Part 1 toe op deze ene lange reeks (waarbij een vroeg `return` zodra één restklasse twee verschillende bekende kleuren bevat het zoeken snel afbreekt).

## Bevindingen & alternatieven
- **Restklasse-check zonder extra geheugen:** In plaats van eerst een patroonstring van lengte $p$ te construeren, volstaat het om per restklasse $r \in [0, p)$ bij te houden welke bekende kleur als eerste is gezien (`Option<u8>`) en bij een afwijkende kleur meteen door te gaan naar $p + 1$.
- **Alternatieve aanpak:** Voor extreem lange strings met veel bekende tekens kun je de kandidaat-periodes vooraf filteren met een prefix-functie (KMP) op de langste aaneengesloten deelreeks zonder `'?'`, of via bitmasks per positie (`1 << color_idx`, en `0b111111` voor `'?'`) met bitwise `AND` controleren of een periode conflictvrij is.