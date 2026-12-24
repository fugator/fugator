---
type: rule
id: STATE-08
title: "Das erste Mal"
status: decided
decisions:
  - "[[ADR-0113]]"
implementation: "Die Zelle ist beim ersten Mal und nach einem Reset leer (`before` ist `None`), und jeder dieser Operatoren gibt dann falsch oder die leere Liste: `step_rising` in [[STATE-04]], `step_falling` in [[STATE-05]], `step_changed` in [[STATE-06]], `eval_became` in [[STATE-09]], `step_added` in [[STATE-11]] und `step_removed` in [[STATE-12]]"
---
# STATE-08 Das erste Mal

> `rising`, `falling`, `changed?`, `became?`, `added` und `removed` vergleichen beim ersten Mal mit dem aktuellen Wert.

Satz N8 ([[ADR-0113]]), wortgleich mit B1 Regel 4 in `korpus/befunde.md` bis auf „und“; kern 4.4 Nr. 6: „Kanten-Operatoren feuern nie bei ihrer Entstehung (B1 Regel 4).“

```fuga clean value=[false|false|false],[false|false|false]
[(rising true) (falling false) (changed? 1)]
```

```fuga clean value=false,false
(defenum Farbe (Nass) (Trocken))
(became? (Trocken) Trocken)
```

```fuga clean value=[],[]
(added [1 2] :key (fn [x] x))
```

```fuga clean value=[],[]
(removed [1 2] :key (fn [x] x))
```

Ein Element, das neu dazukommt, feuert auch nicht, wenn seine Bedingung schon gilt:

```fuga clean value=[false],[false],[false|false]
(let [t (+ (prev t 0) 1)]
  (for-each [x (if (< t 3) [5] [5 6]) :key x] (rising (< 4 x))))
```
