---
type: rule
id: EACH-36
title: "Fehlt die Sammlung, ist das Pause"
status: decided
decisions:
  - "[[ADR-0052]]"
  - "[[ADR-0080]]"
implementation: "noch keine: Das Modell kennt keinen Ausdruck ohne Wert (Kasten `failure` in [[50-fn]])"
---
# EACH-36 Fehlt die Sammlung, ist das Pause

> Fehlt einem `for-each` seine Sammlung, läuft kein Element, und alle Elemente bleiben bestehen: Das ist Pause, nicht das Ende der Instanz (E14 meint mit dem fehlenden Schlüssel eine vorhandene Sammlung ohne ihn).

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „Fehlt sie, läuft kein Element, und alle Elemente bleiben bestehen: Das ist Pause, nicht das Ende der Instanz (E14 meint mit dem fehlenden Schlüssel eine vorhandene Sammlung ohne ihn).“, mit der Quelle ne-abschluss.md 5.2b Regel 4. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

Der zweite Satz von Regel 4 in `ne-abschluss.md` 5.2b, wörtlich ([[ADR-0052]], Z14 und Z15). Z14 rechnet es am Zähler aus Z1: Hat die Sammlung in Tick 4 keinen Wert, ist der Zähler von Strich 7 in Tick 3 bei 3, hat in Tick 4 keinen Wert und ist in Tick 5 bei 4; das Element lebt weiter wie in einem Zweig, der nicht läuft ([[EACH-17]]). Das Modell hält am Port an, denn `stift` ist ein Gerät und keine Island des Programms (Kasten `sources` in [[61-ports]]):

```fuga clean open=sources
(let [striche (port stift striche)]
  (for-each [s striche :key s]
    (let [n (+ (prev n 0) 1)] n)))
```
