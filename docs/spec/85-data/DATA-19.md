---
type: rule
id: DATA-19
title: "Gleiche Maps"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`=` an zwei `MapValue` ([[56-records]]) vergleicht ihre Einträge in ihrer Folge; dass eine Map ein `=` hat, sagt [[DATA-38]]"
---
# DATA-19 Gleiche Maps

> Zwei Maps sind gleich, wenn ihre `entries` gleich sind.

Satz N65 zu P13 ([[ADR-0112]]): Mit der Folge der Einträge aus Karte 3 zählt auch die Reihenfolge, denn sonst gäben zwei gleiche Maps verschiedene Anzeigen.

```fuga clean value=true
(= {"a" 1 "b" 2} {"a" 1 "b" 2})
```

```fuga clean value=false
(= {"a" 1 "b" 2} {"b" 2 "a" 1})
```

```fuga clean value=false
(= {"a" 1 "b" 2} {"a" 1})
```
