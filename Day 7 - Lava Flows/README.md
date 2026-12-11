# Day 7: Lava Flows

## Kern van het probleem
We krijgen een lijst met plaatsbepalingen op de helling van een vulkaan (`X is at 123,456`, `Y is -2,+8 from X`, `Z is between X and Y`) die in willekeurige volgorde staan en onderling van elkaar afhankelijk zijn, inclusief losse componenten die niet vanuit een vast coördinaat op te lossen zijn (`G is +0,-0 from H`).

- **Part 1:** Bepaal de $(x, y)$-coördinaten van de `SHOVEL` (antwoord: `10495,13511`).
- **Part 2:** Bepaal de $(x, y)$-coördinaten van `X` (antwoord: `14259,14236`), waarbij benodigde tussenpunten niet expliciet links van `is` staan, maar impliciet via `between`-relaties en synonieme locatienamen (*aliassen*) vastliggen.

## Onze oplossing

### Part 1: Goal-directed werkstapel met memoïsatie
- Alle regels worden geparseerd naar een `enum Rule` (`At`, `Offset`, `Between`).
- Vanuit het doel (`SHOVEL`) vult een iteratieve werkstapel (`Vec<&str>`) gecombineerd met een `HashMap<String, Coord>` stapsgewijs alleen de benodigde afhankelijkheden in, zodat ongebruikte of onderbepaalde zijtakken worden overgeslagen.

### Part 2: Exacte Gauss-Jordan eliminatie (`i128`)
In Part 2 blijken locaties zowel impliciet (aan de rechterkant van `between`, zoals `QDTF` in `QVHRBV is between QDTF and RTF`) als via synonieme namen (*equivalence classes*, zoals `PGTH == H`) vast te liggen. Omdat $x$- en $y$-coördinaten volledig onafhankelijk van elkaar zijn, herschrijven we alle regels naar twee lineaire vergelijkingssystemen ($A\vec{x} = \vec{b}_x$ en $A\vec{y} = \vec{b}_y$):
- `P is at x,y` $\rightarrow P = x$
- `P is +dx,+dy from Q` $\rightarrow P - Q = dx$
- `P is between A and B` $\rightarrow 2P - A - B = 0$

Met gehele **Gauss-Jordan eliminatie** (inclusief tussentijdse `gcd`-vereenvoudiging om overflow te voorkomen) vegen we de matrix naar gereduceerde rij-echelonvorm (RREF) en lezen we de exacte coördinaten van zowel `SHOVEL` als `X` direct af.

## Bevindingen & alternatieven
- **Van lokale propagatie naar globaal stelsel:** Eerst een enkelvoudige `HashMap<String, Rule>` geprobeerd (overschrijft dubbele regels), daarna bidirectionele constraint propagation (loopt vast zodra twee onbekenden samen in meerdere vergelijkingen zitten zonder op zichzelf oplosbaar te zijn). Gauss-Jordan lost al deze gevallen (aliassen, cycli en onderbepaalde zijtakken) zonder speciale uitzonderingen in één keer op.
- **Alternatieve aanpak:** Voor grotere en ijle (*sparse*) stelsels zou je in plaats van een dichte $N \times N$-matrix eerst *Union-Find* voor aliassen kunnen combineren met iteratieve substitutie op een adjacency list.