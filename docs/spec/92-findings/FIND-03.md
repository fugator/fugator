---
type: rule
id: FIND-03
title: "Was herauskommt, ist ein Loch"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`unread` in [[20-expressions]]; der Typ ist `ANY` ([[54-types]])"
---
# FIND-03 Was herauskommt, ist ein Loch

> Was an einer Stelle herauskommt, an der der Prüfer nicht bestimmt ist, gilt ihm wie ein Loch.

Satz S1c ([[ADR-0109]]). Ein Loch passt an jede Stelle ([[TYPE-06]]), und wo kein Typ erwartet wird, prüft das Modell nicht weiter, was davon abhängt ([[TYPE-07]]). `f` erwartet an der zweiten Stelle ein `Int`, was auch immer an der ersten steht:

```fuga finding=E-TYP-09@2 open=library
(defop f [(x Int) (y Int)] -> Int x)
(f (punkte 1) true)
```

Neben `(punkte 1)` erwartet `+` nichts Festes, wie in `(+ _ true)`:

```fuga clean open=library
(+ (punkte 1) true)
```
