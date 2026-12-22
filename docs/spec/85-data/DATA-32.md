---
type: rule
id: DATA-32
title: "`set-at` an einem Platz, den es nicht gibt"
status: decided
decisions:
  - "[[ADR-0112]]"
implementation: "`eval_set_at` in [[DATA-31]] tauscht nur an einem Platz, den es gibt"
---
# DATA-32 `set-at` an einem Platz, den es nicht gibt

> Gibt es den Platz `i` nicht, ist `(set-at xs i x)` gleich `xs`, und die Runtime warnt.

Satz N47 zu P15 ([[ADR-0112]]): `set-at` trägt kein `!` und darf nach NE3 nicht scheitern; „festgelegtes Ergebnis, Warnung zur Laufzeit“ ist der Weg, den `ne-abschluss.md` dafür geht. Die Warnung zeigt das Modell nicht, wie die von [[COLL-24]].

```fuga clean value=[10|20|30]
(set-at [10 20 30] 3 5)
```

```fuga clean value=[10|20|30]
(set-at [10 20 30] -1 5)
```
