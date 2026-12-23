---
type: rule
id: TEXT-32
title: "Gleiche Strings"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`=` an zwei Strings ([[20-expressions]]) vergleicht ihre Codepunkte; das Python des Modells tut es ebenso"
---
# TEXT-32 Gleiche Strings

> Zwei Strings sind gleich, wenn sie dieselben Codepunkte in derselben Folge haben.

Satz N22, Antwort A auf Karte 5 ([[ADR-0112]]). Dass Strings von selbst vergleichen, sagt [[IFACE-01]].

```fuga clean value=true
(= "bar" "bar")
```

```fuga clean value=false
(= "bar" "Bar")
```

Dasselbe „Süd“ in zwei Schreibweisen des ü ist verschieden, auch als Schlüssel ([[DATA-15]]) und für `hash` ([[RAND-06]]):

```pycon
>>> run_program(read('(= "S\u00fcd" "Su\u0308d")'), 1)
[False]
>>> run_program(read('(= (hash "S\u00fcd") (hash "Su\u0308d"))'), 1)
[False]
>>> run_program(read('(count (keys (group-by ["S\u00fcd" "Su\u0308d" "hof" "S\u00fcd"] (fn [z] z))))'), 1)
[3]
```
