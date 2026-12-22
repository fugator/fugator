---
type: rule
id: TIME-20
title: "cycle knapp unter 1"
status: decided
decisions:
  - "[[ADR-0099]]"
implementation: "`below_one` in [[TIME-20]], das `eval_cycle` in [[TIME-12]] aufruft, gibt für einen Anteil, der auf 1.0 rundet, die größte `Float` unter 1"
---
# TIME-20 `cycle` knapp unter 1

> Rundet der Bruch in `(cycle t d)` auf 1.0, ist das Ergebnis die größte `Float` unter 1.

Aus F1, Teil 4, Antwort (a) ([[ADR-0099]], ohne Karte): [[TIME-12]] verlangt „von 0 bis unter 1“ und „aus dem genauen Bruch einmal gerundet“; wo der Bruch auf 1.0 rundet, gelten beide nicht zugleich. Es gilt „unter 1“, und jeder andere Bruch rundet wie bisher. Die größte `Float` unter 1 ist 1 − 2⁻²⁴.

Die Periode ist drei Einheiten länger als ein Tick, und im zweiten Tick liegt der Bruch knapp unter 1:

```fuga clean value=0.0,0.9999999403953552
(cycle now (+ tick-dt (seconds 0.00000000001)))
```

Weiter weg von 1 rundet der Bruch wie in [[TIME-12]]:

```fuga clean value=0.625
(cycle (+ now (seconds 3.25)) (seconds 2.0))
```

## Modell

```python
def below_one(share):
    """1.0 is not below 1: the greatest Float below it."""
    return 1.0 - 2.0 ** -24 if share == 1.0 else share
```
