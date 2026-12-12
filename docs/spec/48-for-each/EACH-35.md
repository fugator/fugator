---
type: rule
id: EACH-35
title: "for-each braucht seine Sammlung"
status: decided
source: "ne-abschluss.md 5.2b Regel 4"
decisions:
  - "[[ADR-0052]]"
implementation: "noch keine: Das Modell kennt keinen Ausdruck ohne Wert (Kasten `failure` in [[50-fn]])"
---
# EACH-35 `for-each` braucht seine Sammlung

> `for-each` braucht seine Sammlung.

Der erste Satz von Regel 4 in `ne-abschluss.md` 5.2b, wörtlich ([[ADR-0052]], Z14 und Z15). Hat die Sammlung in einem Tick keinen Wert, läuft der `for-each` in diesem Tick nicht; was dann mit den Elementen ist, sagt [[EACH-36]]. Bei einer Sammlung aus einem Port kann der Wert fehlen; das Modell hält am Port an, denn `stift` ist ein Gerät und keine Island des Programms (Kasten `sources` in [[61-ports]]):

```fuga clean open=sources
(let [striche (port stift striche)]
  (for-each [s striche] (* s 2)))
```
