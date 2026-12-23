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

Was `punkte` aus `n` macht, weiß das Modell nicht. Aber `n` ist eine Zahl, ob `Int` oder `Float`, und eine Zahl hat kein Feld und ist kein Record ([[FIND-04]]):

```fuga finding=E-TYP-11@3 open=library
(let [n 1
      a (punkte n)]
  n.x)
```

```fuga finding=E-TYP-09@3 open=library
(let [n 1
      a (punkte n)]
  (with n :x 1))
```

```fuga finding=E-TYP-09@3 open=library
(let [n 1
      a (punkte n)]
  (xfade n (_ 1.0)))
```

Ebenso, wo eine Zahl neben etwas Unbekanntem steht. `fold` gibt die `1` oder einen `wert`, und die `1` ist keine Sammlung, was auch immer `werte` ist:

```fuga finding=E-TYP-07@1 open=library
(any (fold 1 werte (fn [summe wert] wert)))
```

Hat jedes Argument eines Namens der Bibliothek seinen festen Typ, meldet er das falsche auch neben einem unbekannten, bei einem Namen mit Angaben auch dort:

```fuga finding=E-TYP-09@1 open=library
(smoothstep (punkte 1) true 1.0)
```

```fuga finding=E-TYP-09@1 open=library
(noise2 (punkte 1) :seed 1.5)
```

Was nur für ein `Int` falsch wäre, meldet er nicht:

```fuga clean open=library
(let [n 1
      a (punkte n)]
  (+ n 0.5))
```
