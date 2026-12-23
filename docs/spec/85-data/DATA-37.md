---
type: rule
id: DATA-37
title: "Gleiche Listen"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`=` an zwei `Items` ([[48-for-each]]) vergleicht Platz für Platz; dass eine Liste ein `=` hat, sagt [[DATA-38]]"
---
# DATA-37 Gleiche Listen

> Zwei Listen sind gleich, wenn sie gleich viele Elemente haben und jedes gleich dem am selben Platz ist.

Satz N64 zu P13 ([[ADR-0112]]).

```fuga clean value=true
(= [1 2] [1 2])
```

```fuga clean value=false
(= [1 2] [1 2 3])
```

```fuga clean value=false
(= [1 2] [2 1])
```

```fuga clean value=true
(= (range 2) [0 1])
```

Eine leere Liste neben einer leeren desselben Typs:

```fuga clean value=true
(= (list Int) (list Int))
```
