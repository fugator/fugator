---
type: rule
id: CYCLE-04
title: "Ein Befund je Kreis"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`circles` und `circle_without_prev` in [[CYCLE-01]]"
---
# CYCLE-04 Ein Befund je Kreis

> Bindungen, die einander brauchen, sind zusammen ein Kreis, und jeder Kreis bekommt einen Befund, in der Zeile seiner ersten Bindung.

Satz S6d zu P6 ([[ADR-0109]]). `a` braucht `b` und `c`, und beide brauchen `a`: zwei Wege, ein Kreis:

```fuga finding=E-KAUSAL-01@1
(let [a (+ b c) b a c a] 1)
```

```fuga finding=E-KAUSAL-01@2
(let [z 1
      a (+ b 1)
      b (* a 2)]
  z)
```

Zwei Kreise, die nichts verbindet, sind zwei Befunde:

```fuga finding=E-KAUSAL-01@1,E-KAUSAL-01@2
(let [a (+ a 1)
      b (+ b 1)]
  1)
```

Läuft der Kreis durch den Aufruf eines `defop`, sagt [[DEFOP-05]], was gilt.
