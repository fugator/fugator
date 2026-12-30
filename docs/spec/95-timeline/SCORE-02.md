---
type: rule
id: SCORE-02
title: "`(Score A)`"
status: decided
decisions:
  - "[[ADR-0195]]"
implementation: "`WITH_ONE_TYPE` in [[95-timeline]]"
---
# SCORE-02 `(Score A)`

> Der Typ einer Partitur nennt, was ihre Clips tragen: `(Score A)`.

Aus dem Dokument des Pakets ([[ADR-0195]]), wie `(Anim S)` ([[ANIM-02]]). In einem Feld, in einer Signatur und an einem Ausgang; eine Partitur aus `Int` ist keine aus `Float`:

```fuga clean value=0,1
(defrecord Buch (abend (Score Int)) (name String))
(defop laenge [(b Buch)] -> Int (count (clips b.abend)))
(defisland a :tick 60 :out [(s (Score Int) :init (score Int))] (send (score [(clip 1 (seconds 0))]) -> s))
(laenge (Buch :abend (port a s) :name "Mittwoch"))
```

```fuga finding=E-TYP-09@2
(defop laenge [(s (Score Float))] -> Int (count (clips s)))
(laenge (score Int))
```

Fehlt es, hält das Modell an wie an `List` allein (Kasten `library` in [[20-expressions]]):

```fuga clean open=library
(defop laenge [(s Score)] -> Int 1)
1
```
