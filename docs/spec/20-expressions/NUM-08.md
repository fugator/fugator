---
type: rule
id: NUM-08
title: "Literal ohne Punkt"
status: proposed
decisions:
  - "[[ADR-0017]]"
implementation: "number_of in 20-expressions macht ein Literal ohne Punkt zum Int; wo ein Float erwartet wird, hält das Modell an"
---
# NUM-08 Literal ohne Punkt

> Ein Zahlliteral ohne Punkt ist ein `Float`, wo ein `Float` erwartet wird, und sonst ein `Int`.

Ein Literal ohne Punkt passt sich an. In `(+ 1 0.5)` wird nach [[NUM-07]] für die `1` ein `Float` erwartet; sie ist also ein `Float`, und die Summe ist 1.5. Ebenso vergleicht `(< 1 0.5)` zwei `Float`, und `(/ 1 0.5)` ist 2.0. Das Modell sieht einer Zahl nicht an, ob sie aus einem Literal kommt, und hält an.

```fuga clean open=signatures
(+ 1 0.5)
```

```fuga clean open=signatures
(< 1 0.5)
```

```fuga clean open=signatures
(/ 1 0.5)
```

Wo nichts einen `Float` erwartet, ist es ein `Int`:

```fuga clean value=1
1
```

Dass ein erwarteter Typ in eine Rechnung hineinwirkt, wie in `(rgb (+ 1 2) 0 0)`, sagt [[TYPE-01]]; wo sonst ein Typ erwartet wird, etwa am Parameter einer Funktion, [[TYPE-05]]. In den Startwert eines `prev` wirkt keine Erwartung ([[PREV-07]]); ob der Typ der Zelle an dem erwartet wird, was in sie kommt, fragt [[NR-45]].
