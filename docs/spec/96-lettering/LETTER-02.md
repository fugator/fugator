---
type: rule
id: LETTER-02
title: "Die mitgebrachte Schrift"
status: decided
decisions:
  - "[[ADR-0161]]"
implementation: "kein eigener Code: Das Modell rechnet jede Schrift, auch die mitgebrachte, mit den Maßen der Probeschrift (T1, [[LETTER-24]])"
---
# LETTER-02 Die mitgebrachte Schrift

> Nennt ein Text keine Schrift, gilt die, die Fugator mitbringt.

Satz N2, die Antwort A auf Karte K3 ([[ADR-0161]]): „Fugator bringt eine mit (Inter)“. Welche das ist, steht nicht im Programm; auf jedem Rechner ist es dieselbe ([[ZS-10]]).

```pycon
>>> picture('(text "a" :size 2.0)', 4, 2)
'4x2[0.0;1.0;1.0;0.0|0.0;1.0;1.0;0.0]'
```
