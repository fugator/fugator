---
type: rule
id: COLL-04
title: "Über Sammlungen wird nie geliftet"
status: decided
decisions:
  - "[[ADR-0052]]"
implementation: "folgt aus dem Gerüst: Kein Operator des Modells rechnet von selbst über die Elemente einer Sammlung ([[20-expressions]]), und `if` gibt den Wert seines Zweigs als Ganzes"
---
# COLL-04 Über Sammlungen wird nie geliftet

> Über Sammlungen wird nie geliftet; eine Typvariable steht dabei auch für eine Liste.

Der zweite Satz von Z8 ([[ADR-0052]]), nach W4: Raster werden geliftet und nie durchlaufen, Sammlungen werden durchlaufen und nie geliftet (kern 5.1). `+` rechnet nicht Element für Element. Was es mit zwei Listen macht, sagen die Typen, und das Modell hält an:

```fuga clean open=signatures
(+ [1 2] [3 4])
```

Eine Typvariable steht auch für eine Liste: `if` gibt die Liste seines Zweigs als Ganzes, und die beiden Zweige dürfen verschieden lang sein:

```fuga clean value=[1],[2|3],[2|3]
(let [t (+ (prev t -1) 1)]
  (if (< t 1) [1] [2 3]))
```
