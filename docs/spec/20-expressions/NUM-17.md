---
type: rule
id: NUM-17
title: "Gleich mit zwei Float"
status: decided
decisions:
  - "[[ADR-0022]]"
implementation: "`ALWAYS` und die Tabelle der Rechenzeichen in [[20-expressions]] vergleichen zwei Float mit dem Vergleich von Python, der IEEE 754 folgt"
---
# NUM-17 Gleich mit zwei `Float`

> `=` mit zwei `Float` ist wahr, wenn beide nach IEEE 754 gleich sind, und sonst falsch.

Nach IEEE 754 sind −0.0 und 0.0 gleich, obwohl ihre Bits verschieden sind, und ein NaN ist keinem Wert gleich, auch nicht sich selbst. Ein NaN kann das Modell noch nicht bilden (Kasten `non-finite`).

```fuga clean value=true
(= -0.0 0.0)
```

```fuga clean value=false
(= 0.5 0.25)
```

In binary32 ist die Summe von 0.1 und 0.2 genau der Wert des Literals 0.3 ([[NUM-02]]), der Unterschied von 0.3 und 0.1 aber nicht der von 0.2, weil jede Rechnung für sich rundet ([[NUM-11]]):

```fuga clean value=true
(= (+ 0.1 0.2) 0.3)
```

```fuga clean value=false
(= (- 0.3 0.1) 0.2)
```

Ob sich ein Wert geändert hat, sagt nicht `=`, sondern seine Bits (`kern.md` 7 Nr. 14).
