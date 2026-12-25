---
type: rule
id: PURE-32
title: "Ein wiederholter Tick rechnet mit derselben Grenze"
status: decided
decisions:
  - "[[ADR-0042]]"
implementation: "die Grenze ist eine Zahl in [[PURE-30]]; der Tick liest nichts vom Rechner"
---
# PURE-32 Ein wiederholter Tick rechnet mit derselben Grenze

> Weil die Zahl zur Schrittfunktion gehört, rechnet ein Tick, den ZS-10 wiederholt, mit derselben Zahl.

Der vierte Satz der Empfehlung zu P3 ([[ADR-0042]]). Die Zahl ist die Grenze der Tiefe ([[PURE-30]]); [[ZS-10]] sagt, dass ein Tick, noch einmal gerechnet, dasselbe ergibt. Eine Grenze, die am Rechner hängt, etwa an der Größe des Stapels, wäre auf einer Kopie oder im Replay eine andere; so sagt es die Empfehlung zu P3 gegen die anderen Antworten.

Bei der Vorgabe 1000 ([[PURE-59]]) ergibt das in jedem Tick -1, und ein wiederholter Tick ebenso:

```fuga clean value=-1,-1
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(try (tief 100000) :else -1)
```
