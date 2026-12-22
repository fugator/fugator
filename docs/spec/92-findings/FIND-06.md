---
type: rule
id: FIND-06
title: "Je Form ein Hinweis"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "kein eigener Code: Die Regeln dieser Codes geben je Form einen Befund, [[RESET-05]] und [[RESET-06]] je Zeile einen"
---
# FIND-06 Je Form ein Hinweis

> `W-ZUSTAND-…` und `W-HINWEIS-…` stehen an jeder Form, zu der sie etwas sagen, je Form einmal und auch mehrmals in einer Zeile; nur `W-HINWEIS-13` und `W-HINWEIS-14` stehen je Zeile einmal.

Satz S2f zu P2 ([[ADR-0109]]), mit der Ausnahme aus dem Nachtrag des Pakets. Zwei `prev` ohne Namen in einer Zeile ([[PREV-05]]):

```fuga finding=W-ZUSTAND-03@1,W-ZUSTAND-03@1 value=0
(+ (prev (+ 1 2) 0) (prev (+ 3 4) 0))
```

Ein Aufruf, der zwei Dinge zugleich übergeht, bekommt seinen Hinweis einmal ([[FN-21]]).

Die Ausnahme steht so in [[ADR-0070]]: „Je Zeile kommt ein Hinweis.“ Beide `every` lesen mit ihrer Bedingung Zustand, den der Cue neu beginnen lässt ([[RESET-05]]):

```fuga finding=W-HINWEIS-13@2
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 5) (every 2 (every 3 t))))
```
