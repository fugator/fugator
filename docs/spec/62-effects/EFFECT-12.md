---
type: rule
id: EFFECT-12
title: "Eine Wirkung ohne Wert bleibt aus"
status: decided
decisions:
  - "[[ADR-0041]]"
implementation: "`evaluate` und `evaluate_body` in [[20-expressions]]: Ein `send` und ein `output` brauchen ihren Wert wie jede Form"
---
# EFFECT-12 Eine Wirkung ohne Wert bleibt aus

> Eine Wirkung, der ein Wert fehlt, bleibt aus; die anderen Wirkungen des Ticks gehen hinaus.

Bestätigt als Z6 ([[ADR-0041]]), aus NE 5.2b Regel 6 (`brainstorming/ne-abschluss.md`): "Eine Wirkung, der ein Wert fehlt, bleibt aus.", und aus dem Nachtrag zu ND vom 02.12.2026 (`brainstorming/nd-abschluss.md`): "Es setzt nur aus, was den Wert des gescheiterten Ausdrucks braucht; alles andere in der Island schreibt und sendet." Einem Ausdruck fehlt ein Wert, wenn er scheitert oder wenn ihm ein Wert fehlt, den er braucht (NE 5.2b Regel 1).

`(raise "kaputt")` scheitert in jedem Tick, und `x` fehlt der Wert. Nach dem Satz bleibt das erste `send` aus, 1 geht trotzdem an `q`, und der Wert ist 2. Den Typ von `x` legt hier die `0` fest, denn ohne sie wäre er unbestimmt ([[FAIL-16]]):

```fuga finding=W-HINWEIS-30@1 value=2,2 effects=1->q,1->q
(let [x (+ 0 (raise "kaputt"))]
  (send x -> p)
  (send 1 -> q)
  2)
```
