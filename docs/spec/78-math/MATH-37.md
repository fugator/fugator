---
type: rule
id: MATH-37
title: "Das Rauschen begrenzen"
status: decided
decisions:
  - "[[ADR-0107]]"
---
# MATH-37 Das Rauschen begrenzen

> `noise2` und `noise3` begrenzen das Ergebnis mit `(clamp r -1.0 1.0)`.

Satz N32 zu Karte 2 und P10 ([[ADR-0107]]), mit der Antwort A der Karte 2. Genau gerechnet liegt der Wert zwischen −1 und 1; `clamp` ([[LIB-16]]) fängt die Rundung am Rand. Zeigen alle vier Ecken einer Zelle von ihrer Mitte weg, ist der Wert dort −1:

```fuga clean value=-1.0
(noise2 (vec2 -49.5 1.5))
```

```pycon
>>> bounded_noise(1.0000001), bounded_noise(-0.5)
(1.0, -0.5)
```

## Modell

```python
def bounded_noise(r):
    return f_clamp(r, -1.0, 1.0)
```
