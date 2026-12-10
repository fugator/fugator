---
type: rule
id: MATCH-05
title: "Ein Wort, das wie ein Fall heißt"
status: proposed
decisions:
  - "[[ADR-0036]]"
implementation: "noch keine: Das Modell kennt `match` nicht (Kasten `patterns` in [[58-match]])"
---
# MATCH-05 Ein Wort, das wie ein Fall heißt

> Heißt ein einzelnes Wort im Muster wie ein Fall des Typs, etwa `Malen` statt `(Malen)`, ist das ein Fehler: Als Name bände es jeden Wert, und der Zweig finge alles.

Eine Folge von F4 A, bestätigt als Z14 ([[ADR-0036]]). Ein Fall steht im Muster in Klammern ([[ENUM-02]]). Hier steht `Malen` ohne Klammern, und das ist ein Fehler:

```fuga clean open=library
(defenum Modus (Malen) (Ruhe))
(match (Ruhe)
  (Malen 1)
  (_ 0))
```

In Klammern ist es der Fall, und der Wert ist 0:

```fuga clean open=library
(defenum Modus (Malen) (Ruhe))
(match (Ruhe)
  ((Malen) 1)
  (_ 0))
```

Ein Wort, das nicht wie ein Fall des Typs heißt, ist ein Name ([[MATCH-02]]); hier fängt `m` jeden Wert, und der Wert ist 2:

```fuga clean open=library
(defenum Modus (Malen) (Ruhe))
(match (Ruhe)
  ((Malen) 1)
  (m 2))
```
