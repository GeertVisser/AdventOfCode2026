# Day 6: Obscured Airfield

## Kern van het probleem
We krijgen een ongerichte graaf van onderling verbonden lampjes (`7-8`, `5-7,6,2`, etc.) zonder coördinaten. Alle lampjes vormen samen een vierkant $N \times N$ rooster (waarbij hoekpunten 2 buren hebben, randpunten 3 en binnenpunten 4).

- **Part 1:** Reconstrueer het $N \times N$ rooster vanuit de draadverbindingen en bepaal het ID van het middelste lampje (antwoord: `1487`).
- **Part 2:** Roteer en spiegel het gereconstrueerde rooster op het echte vliegveld door lampjes `1`, `2` en `3` op hun vaste ankercoördinaten (`47,30`, `29,59` en `56,35`) te plaatsen, en bepaal de $(x, y)$-coördinaten van lampje `2026`.

## Onze oplossing

### Part 1: Roosterreconstructie vanuit graaf-topologie
1. Bouw een ongerichte adjacency list (`HashMap<u64, HashSet<u64>>`) en bepaal de zijdelengte $N = \sqrt{\text{aantal knopen}}$.
2. Kies een hoekpunt met exact **2 buren** als linksbovenhoek `(0, 0)` (voor Part 1 verandert roteren of spiegelen niets aan het exacte middelpunt `(N / 2, N / 2)`).
3. Bouw de bovenste rij `(0, 1..N)` op door steeds een nog niet geplaatste buur met maximaal 3 buren te kiezen.
4. Vul vervolgens rij voor rij `(1..N, 0..N)` aan: onder elk al geplaatst vakje `(r - 1, c)` heeft dat lampje nog precies één overgebleven buur in de graaf.

### Part 2: Affiene coördinatentransformatie in `i64`
Met de roosterposities $(r_i, c_i)$ en doelcoördinaten $(x_i, y_i)$ van de drie niet-collineaire ankerpunten $P_1, P_2, P_3$ lossen we de stapvectoren voor één stap omlaag ($\vec{u} = (dx_r, dy_r)$) en één stap naar rechts ($\vec{v} = (dx_c, dy_c)$) exact op via de regel van Cramer:
- $\Delta r_2 = r_2 - r_1, \quad \Delta c_2 = c_2 - c_1$ (en idem voor $P_3$)
- $\det = \Delta r_2 \cdot \Delta c_3 - \Delta c_2 \cdot \Delta r_3$
- Vanuit $P_1$ rekenen we daarna direct naar lampje `2026` op $(r_t, c_t)$:
  $$x = x_1 + (r_t - r_1) \cdot dx_r + (c_t - c_1) \cdot dx_c, \qquad y = y_1 + (r_t - r_1) \cdot dy_r + (c_t - c_1) \cdot dy_c$$

## Bevindingen & alternatieven
- **Volledig in gehele getallen (`i64`):** Door geen wortels (`sqrt`) of `f64`-rotatiematrices te gebruiken — en pas op het eind door `det` te delen — zijn alle berekeningen en controles (`debug_assert_eq!`) 100% exact en vrij van afrondingsfouten.
- **Alternatieve aanpak:** In plaats van eerst het abstracte rooster op te bouwen en daarna een affiene mapping toe te passen, had je ook direct vanuit de 3 ankerpunten via BFS/floodfill het veld kunnen invullen zodra de vectorrichtingen van twee loodrechte buren bekend zijn.