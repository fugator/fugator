---
type: rule
id: FIND-08
title: "Ein Hinweis steht an seiner Form"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "kein eigener Code: Jede Regel gibt die Zeile ihres Befunds selbst an"
---
# FIND-08 Ein Hinweis steht an seiner Form

> Ein Hinweis steht in der Zeile, in der die Form beginnt, zu der er etwas sagt, auch wenn der Grund in einer anderen Zeile steht.

Satz S4g zu P4 ([[ADR-0109]]). Bei einem Hinweis ist nichts falsch, darum sagt [[FIND-07]] hier nichts. Welche Form es ist, sagt seine Regel. `W-ZUSTAND-03` steht am `prev`, nicht am Ausdruck ohne Namen ([[PREV-05]]):

```fuga finding=W-ZUSTAND-03@1 value=0,3
(prev
  (+ 1 2) 0)
```

`W-HINWEIS-13` steht am `every`, nicht am `reset-when`, der den Schlag verschiebt ([[RESET-05]]):

```fuga finding=W-HINWEIS-13@3
(let [t (+ (prev t 0) 1)]
  (reset-when (= t 5)
    (every 2
      t)))
```
