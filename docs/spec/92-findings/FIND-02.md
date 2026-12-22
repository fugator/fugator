---
type: rule
id: FIND-02
title: "Ein Halt nimmt anderen Stellen nichts"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`place` in [[20-expressions]]: Eine Regel, die an einer Stelle anhält, merkt sich den Halt und geht zur nächsten weiter"
---
# FIND-02 Ein Halt nimmt anderen Stellen nichts

> Ist der Prüfer an einer Stelle nicht bestimmt, prüft er trotzdem jede andere, die nicht unter einer Form steht, die er nicht kennt.

Satz S1b ([[ADR-0109]]). Der Fehler steht hinter der offenen Stelle. Ob ein Programm ihn bekommt, hängt nicht von der Folge der Zeilen ab:

```fuga finding=E-SAMMLUNG-08@3 open=library
(let [xs (punkte 1)
      ys (append xs [1])
      zs (append (range 3) [1])]
  zs)
```

Unter einer Form, die das Modell nicht kennt, liest der Prüfer nichts ([[ADR-0010]]); hier meldet er weder den Kreis noch den falschen Typ:

```fuga clean open=library
(let [a (punkte a (+ 1 true))]
  a)
```
