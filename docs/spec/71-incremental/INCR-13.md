---
type: rule
id: INCR-13
title: "Was sich in jedem Tick ändert"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "nf-abschluss.md Abschnitt 5, Punkt 2 (NF Schritt 3, erster Teil, entschieden am 03.12.2026)"
implementation: "keiner: An `now`, `random`, `new-id` und nativem Code hält das Modell an (Kästen `time-values` und `library`)"
---
# INCR-13 Was sich in jedem Tick ändert

> `now`, `random` und `new-id` ändern sich in jedem Tick; nativer Code, der etwas außerhalb seiner Argumente liest, zählt ebenso.

Aus `nf-abschluss.md` Abschnitt 5, Punkt 2, wörtlich; `kern.md` 7 Nr. 14 lässt den zweiten Teil weg (Z2, [[ADR-0085]]). Von Hand: `(for-each [s striche] (wackeln s (seconds now)))` läuft in jedem Tick. Das Modell hält an `now` an:

```fuga clean open=time-values
(for-each [x [1.0 2.0]] (* x now))
```
