# Day 3: Foggy Forest

## Kern van het probleem
We krijgen een 2D-rooster van een bos met bomen (`#`) en open grond (`.`), en moeten tellen hoeveel vierkanten worden gevormd door vier bomen op de hoekpunten:

- **Part 1:** Tel alle **as-uitgelijnde** vierkanten (horizontale en verticale zijden) met `#` op alle 4 hoeken.
- **Part 2:** Tel **alle** vierkanten met `#` op alle 4 hoeken, inclusief gedraaide vierkanten onder willekeurige hoek.

## Onze oplossing

### Part 1: Rooster-scan over positie en zijdelengte
1. Sla de kaart op als een 2D-rooster (of set van `(r, c)`-coördinaten).
2. Loop over elk mogelijk linksbovenpunt `(r, c)` en elke geldige zijdelengte $d \ge 1$ binnen de grenzen van het rooster.
3. Controleer of `(r, c)`, `(r, c + d)`, `(r + d, c)` en `(r + d, c + d)` alle vier een `#` bevatten en tel elk geldig vierkant mee.

### Part 2: Vectorrotatie over elk paar bomen
Een vierkant wordt volledig bepaald door één zijde-vector $\vec{v} = (dr, dc)$ tussen twee bomen $P_1 = (r_1, c_1)$ en $P_2 = (r_2, c_2)$:
1. Verzamel alle coördinaten van bomen in een `Vec<(i64, i64)>` én in een `HashSet` (of 2D `Vec<Vec<bool>>`) voor $O(1)$-opzoektijd.
2. Loop over elk geordend paar bomen $(P_1, P_2)$ met $P_1 \neq P_2$ en bereken $\Delta r = r_2 - r_1$ en $\Delta c = c_2 - c_1$.
3. Roteer $(\Delta r, \Delta c)$ met $90^\circ$ naar één vaste kant (bijv. $(- \Delta c, \Delta r)$) om de andere twee hoekpunten te vinden:
   $$P_3 = (r_2 - \Delta c,\; c_2 + \Delta r), \qquad P_4 = (r_1 - \Delta c,\; c_1 + \Delta r)$$
4. Controleer of zowel $P_3$ als $P_4$ binnen het rooster ligt én een boom bevat.
5. Omdat elk vierkant 4 geordende zijden heeft (één voor elke hoek in dezelfde draairichting), wordt elk uniek vierkant precies 4 keer geteld; deel het eindtotaal door `4`.

## Bevindingen & alternatieven
- **Uniforme formule voor Part 1 & 2:** Part 1 is het speciale geval van Part 2 waarin $\Delta r = 0$ (of $\Delta c = 0$). Door Part 2 met vectorrotatie op te lossen, vang je alle vierkanten — recht én schuin — met dezelfde geheeltallige optelling/aftrekking zonder goniometrie of floats.
- **Alternatieve aanpak:** In plaats van achteraf delen door `4` kun je ook elk paar $(P_1, P_2)$ als diagonaal besch