# Day 2: Fulminating Farmland

## Kern van het probleem
Een landbouwrobot volgt een programma van kleurinstructies (`r`, `o`, `y`, `g`, `b`, `v`) langs een zich eindeloos herhalend pad van 6 kleuren (`roygbv...`), startend op `r`. Elke instructie laat de robot vooruit rijden naar het eerstvolgende waypoint van die kleur (een stap van `1` t/m `6`).

- **Part 1:** Bereken de totale afstand die de robot aflegt bij het exact uitvoeren van het gegeven programma.
- **Part 2:** Herschik de bestaande instructies met een *greedy* strategie — kies op elk punt uit de nog beschikbare letters degene die de grootste stap (`6` down to `1`) oplevert — en bereken de nieuwe totale afstand.

## Onze oplossing

### Part 1: Modulair rekenen (`% 6`)
1. Wijs elke kleur een index `0..6` toe (`r = 0, o = 1, y = 2, g = 3, b = 4, v = 5`).
2. Houd de huidige kleurpositie `pos` bij (startend op `0`).
3. Voor elke volgende doelkleur `next` is de afgelegde afstand:
   $$\text{stap} = \begin{cases} 6 & \text{als } \text{next} == \text{pos} \\ (\text{next} + 6 - \text{pos}) \bmod 6 & \text{anders} \end{cases}$$
4. Tel alle stappen op en werk `pos = next` bij.

### Part 2: Greedy selectie op basis van kleurvoorraad
1. Tel eerst hoe vaak elke van de 6 kleuren in het programma voorkomt in een vaste array `counts: [usize; 6]`.
2. Loop net zo vaak als de lengte van het programma: controleer vanaf de huidige positie `pos` de kandidaatkleuren in aflopende volgorde van stapgrootte (`step` van `6` terug naar `1`, met kleur `(pos + step) % 6`).
3. Kies de eerste kleur waarvan `counts[next] > 0`, verlaag de voorraad met `1`, tel `step` op bij het totaal en zet `pos = next`.

## Bevindingen & alternatieven
- **$O(1)$ geheugen door vaste 6-elementen-array:** Omdat er maar 6 kleuren zijn, heb je geen `HashMap` of string-manipulatie nodig; een `[usize; 6]`-frequentietabel maakt Part 2 razendsnel in $O(N)$ tijd zonder de herschikte string echt op te bouwen.
- **Waarom greedy hier altijd werkt:** Elke stap van lengte 6 landt weer op dezelfde kleur, terwijl elke kortere stap precies één positie verder doorschuift; door telkens de grootst mogelijke stap te pakken maximaliseer je lokaal én globaal het aantal volledige rondes van 6.