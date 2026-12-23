---
type: rule
id: RASTER-59
title: "Wie die Größe umgerechnet wird"
status: decided
source: "E17 Regel 10"
decisions:
  - "[[ADR-0058]]"
implementation: "`resized` in [[RASTER-58]], mit `:resize` `held_anew` in [[RASTER-77]]."
---
# RASTER-59 Wie die Größe umgerechnet wird

> Größe eines Rasters wird umgerechnet (`Color` und Daten linear, `Int` und `Bool` nächster Nachbar; `:resize` an der Zelle ändert das, auch auf Neubeginn).

Der Satz aus E17 Regel 10, wörtlich ([[ADR-0058]], Z1.33). Die Beispiele stehen unter [[RASTER-58]]: Wie umgerechnet wird, zeigt die Funktion dort, `Int` mit dem nächsten Nachbarn; wann sich die Größe in einer Zelle ändert, sagt [[RASTER-76]], und was `:resize` an der Zelle annehmen kann, [[RASTER-70]]. Ändert sich eine Größe im Text, ändert sich die Zelle nicht, und `+` scheitert an zwei Größen ([[RASTER-24]]):

```pycon
>>> print(resized(Raster((2, 1), (0, 1)), (4, 1)))
4x1[0;0;1;1]
```

```fuga clean open=failure ticks=2 size=4x1
(let [ganz 1.0
      k (prev ganz 0.5)
      s (+ (prev s (generate (rel k) (fn [p] p.px.x))) (generate (rel k) (fn [p] 0)))]
  s)
```
