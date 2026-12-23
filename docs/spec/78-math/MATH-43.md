---
type: rule
id: MATH-43
title: "Der Farbton"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-43 Der Farbton

> Der Farbton H ist (g − b)/C, plus 6, wenn das kleiner als 0 ist, wenn M gleich r ist; sonst (b − r)/C + 2, wenn M gleich g ist; sonst (r − g)/C + 4.

Satz N38 zu Karte 3 und P17 ([[ADR-0107]]), mit der Antwort A der Karte 3. H zählt in Sechsteln von 0 bis unter 6: Rot 0, Gelb 1, Grün 2, Cyan 3, Blau 4, Magenta 5. Jede Rechnung ist eine Grundrechenart nach [[NUM-11]], in der Folge, in der der Satz sie schreibt. Bei gleichen größten Kanälen entscheidet die Folge r, g, b, was am Ergebnis nichts ändert, weil die Formel an den Grenzen der Sechstel stetig ist: Gelb, (1, 1, 0), hat den Farbton 1 über r wie über g, und eine halbe Umdrehung macht Blau daraus.

```pycon
>>> hue_of(1.0, 1.0, 0.0, 1.0, 1.0), hue_of(0.0, 1.0, 1.0, 1.0, 1.0), hue_of(0.0, 0.0, 1.0, 1.0, 1.0), hue_of(1.0, 0.0, 0.5, 1.0, 1.0)
(1.0, 3.0, 4.0, 5.5)
>>> hue_of(1.0, 0.5, 0.0, 1.0, 1.0)
0.5
```

```fuga clean value=[0.0|0.0|1.0|1.0]
(let [c (shift-hue (rgb 1 1 0) 0.5)] [c.r c.g c.b c.a])
```

```fuga clean value=[1.0|0.0|1.0|1.0]
(let [c (shift-hue (rgb 0 1 0) 0.5)] [c.r c.g c.b c.a])
```

```fuga clean value=[1.0|1.0|0.0|1.0]
(let [c (shift-hue (rgb 0 0 1) 0.5)] [c.r c.g c.b c.a])
```

Ohne Drehung kommt die Farbe bis auf die Rundung zurück, auch wo H unter 0 läge. Hier geht jede Rechnung auf, und sie kommt genau zurück:

```fuga clean value=[1.0|0.0|0.5|1.0]
(let [c (shift-hue (rgb 1.0 0.0 0.5) 0.0)] [c.r c.g c.b c.a])
```

## Modell

```python
def hue_of(r, g, b, top, spread):
    if top == r:
        h = f_over(f_minus(g, b), spread)
        return f_plus(h, 6.0) if h < 0 else h
    if top == g:
        return f_plus(f_over(f_minus(b, r), spread), 2.0)
    return f_plus(f_over(f_minus(r, g), spread), 4.0)
```
