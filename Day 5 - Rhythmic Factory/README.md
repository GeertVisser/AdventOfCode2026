# Day 5: Rhythmic Factory

## Kern van het probleem
Een magnetron start op `0` en heeft knoppen die het getal op het scherm transformeren: cijfers achteraan plakken (`[A]`), vermenigvuldigen (`[*A]`), geheeltallig delen (`[/A]`), cijfers vervangen (`[A->B]`), omzetten naar octale weergave (`[oct]`) of het laatste cijfer wissen (`[bksp]`).

- **Part 1:** Bereken de som van alle unieke getallen die vanaf `0` bereikbaar zijn in **maximaal 3 knopdrukken**.
- **Part 2:** Bereken de som van alle unieke getallen die bereikbaar zijn in **een willekeurig aantal knopdrukken**, waarbij het scherm maximaal 4 cijfers kan tonen (waarden $\ge 10\,000$ worden genegeerd en laten het scherm ongewijzigd).

## Onze oplossing

### Part 1: Gelaagde BFS (diepte $\le 3$)
1. Parseer elke knop naar een `enum Button` (`Append(u64)`, `Mul(u64)`, `Div(u64)`, `Replace(String, String)`, `Oct`, `Bksp`).
2. Voer vanuit startwaarde `0` een breadth-first search (BFS) uit over precies 3 stappen (`0..3`), waarbij een `HashSet<u64>` alle bezochte getallen bijhoudt zodat dubbele toestanden niet opnieuw worden uitgebreid.
3. Sommeer alle unieke waarden in de `HashSet`.

### Part 2: Onbegrensde BFS over een begrensde toestandsruimte ($0 \dots 9999$)
1. Gebruik dezelfde `apply(button, value)`-logica, maar voeg de schermbeperking toe: als de nieuwe waarde $> 9999$ is, verandert de waarde niet.
2. Start een standaard BFS met een `VecDeque<u64>` en `HashSet<u64>` vanuit `0` tot de wachtrij leeg is. Omdat het scherm maximaal 4 cijfers toont, zijn er hooguit $10\,000$ mogelijke toestanden en termineert de zoektocht in enkele milliseconden.
3. Sommeer alle bereikte waarden in de `HashSet`.

## Bevindingen & alternatieven
- **Begrensde toestandsruimte maakt Part 2 triviaal:** Zonder 4-cijferlimiet zou de zoekruimte oneindig groeien door `[A]` en `[*A]`, maar door de bovengrens van `9999` kun je `HashSet<u64>` zelfs vervangen door een vaste `[bool; 10_000]`-array voor nul heap-allocaties tijdens het zoeken.
- **Let op bij `[A->B]` en `[oct]`:** Operaties als `[0->8]` op `0` (`8`) of `format!("{val:o}").parse::<u64>()` voor `[oct]` zijn het makkelijkst en minst foutgevoelig op stringniveau te implementeren, waarna je het resultaat terugparseert naar `u64` en meteen op `<= 9999` checkt.