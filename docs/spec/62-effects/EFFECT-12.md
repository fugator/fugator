---
type: rule
id: EFFECT-12
title: "Eine Wirkung ohne Wert bleibt aus"
status: proposed
decisions:
  - "[[ADR-0041]]"
implementation: "noch keine: Fehlende Werte kennt das Modell nicht (Kasten `holes` in [[20-expressions]]), `raise` auch nicht (Kasten `library`)"
---
# EFFECT-12 Eine Wirkung ohne Wert bleibt aus

> Eine Wirkung, der ein Wert fehlt, bleibt aus; die anderen Wirkungen des Ticks gehen hinaus.

Bestätigt als Z6 ([[ADR-0041]]), aus NE 5.2b Regel 6 (`brainstorming/ne-abschluss.md`): "Eine Wirkung, der ein Wert fehlt, bleibt aus.", und aus dem Nachtrag zu ND vom 02.12.2026 (`brainstorming/nd-abschluss.md`): "Es setzt nur aus, was den Wert des gescheiterten Ausdrucks braucht; alles andere in der Island schreibt und sendet." Einem Ausdruck fehlt ein Wert, wenn er scheitert oder wenn ihm ein Wert fehlt, den er braucht (NE 5.2b Regel 1).

`(raise "kaputt")` scheitert in jedem Tick, und `x` fehlt der Wert. Nach dem Satz bleibt das erste `send` aus, 1 geht trotzdem an `q`, und der Wert ist 2. Das Modell kennt `raise` nicht (Kasten `library` in [[20-expressions]]) und hält auch an den Zielen an (Kasten `main-ports` in [[62-effects]]):

```fuga clean open=library
(let [x (raise "kaputt")]
  (send x -> p)
  (send 1 -> q)
  2)
```
