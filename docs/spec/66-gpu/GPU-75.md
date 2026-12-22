---
type: rule
id: GPU-75
title: "Ein Schritt, der springt"
status: proposed
decisions:
  - "[[ADR-0129]]"
implementation: "Das Modell rechnet auf jedem Ort die Bedeutung ([[GPU-16]]); was eine GPU davon abweichen darf, misst die Engine an ihrer eigenen Referenz auf der CPU."
---
# GPU-75 Ein Schritt, der springt

> Was für einen Vergleich gilt, gilt für jeden Schritt mit `Float`, dessen Ergebnis an einer Stelle springt, etwa für `int`, `floor`, `ceil` und `round`.

Satz N22 ([[ADR-0129]]), ohne Karte, zu dem, was [[NR-100]] hat. Die Karte sprach nur vom Vergleich; diese Schritte haben dieselbe Form. 0.7 mal 10.0 rundet zu 7.0, die Nachbarzahl darunter ist 6.999999523162842. `int` gibt 7; eine GPU darf hier 7 oder 6 geben:

```fuga clean value=gpu<7>
(let [ps (pool Float :capacity 1 :init (fn [i] 0.7))]
  (for-each [x ps] (int (* x 10.0))))
```

7.5 liegt weit von jeder ganzen Zahl. Hier gibt jede GPU 7:

```fuga clean value=gpu<7>
(let [ps (pool Float :capacity 1 :init (fn [i] 0.75))]
  (for-each [x ps] (int (* x 10.0))))
```
