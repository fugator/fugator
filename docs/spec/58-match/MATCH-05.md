---
type: rule
id: MATCH-05
title: "Ein Wort, das wie ein Fall heißt"
status: proposed
decisions:
  - "[[ADR-0036]]"
diagnostic: E-MUSTER-03
---
# MATCH-05 Ein Wort, das wie ein Fall heißt

> Heißt ein einzelnes Wort im Muster wie ein Fall des Typs, etwa `Malen` statt `(Malen)`, ist das ein Fehler: Als Name bände es jeden Wert, und der Zweig finge alles.

Eine Folge von F4 A, bestätigt als Z14 ([[ADR-0036]]). Ein Fall steht im Muster in Klammern ([[ENUM-02]]). Hier steht `Malen` ohne Klammern, und das ist ein Fehler:

```fuga finding=E-MUSTER-03@3
(defenum Modus (Malen) (Ruhe))
(match (Ruhe)
  (Malen 1)
  (_ 0))
```

In Klammern ist es der Fall, und der Wert ist 0:

```fuga clean value=0
(defenum Modus (Malen) (Ruhe))
(match (Ruhe)
  ((Malen) 1)
  (_ 0))
```

Ein Wort, das nicht wie ein Fall des Typs heißt, ist ein Name ([[MATCH-02]]); hier fängt `m` jeden Wert, und der Wert ist 2:

```fuga clean value=2
(defenum Modus (Malen) (Ruhe))
(match (Ruhe)
  ((Malen) 1)
  (m 2))
```

Das gilt auch, wenn der Typ des Werts erst aus einem Aufruf folgt. Hier bekommt `m` den Typ `Modus` erst durch `(f (Ruhe))`:

```fuga finding=E-MUSTER-03@2
(defenum Modus (Ruhe) (Wild))
(let [f (fn [m] (match m (Wild 1) (_ 0)))]
  (f (Ruhe)))
```

## Modell

Den Befund findet der Prüfer der Typen ([[54-types]], `pattern_type` in [[58-match]]); die Regel gibt ihn.

```python
@rule('MATCH-05')
def word_like_a_case(facts):
    return typed_findings(facts, 'E-MUSTER-03')
```
