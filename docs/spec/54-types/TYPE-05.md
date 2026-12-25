---
type: rule
id: TYPE-05
title: "Wo ein Typ erwartet wird"
status: decided
decisions:
  - "[[ADR-0036]]"
implementation: "`call_with` und die Rechenzeichen im Prüfer der Typen ([[54-types]]), `build_record` und `build_case` in [[56-records]]: An jeder dieser Stellen wird der Typ erwartet, den die Signatur, das Feld oder der Payload nennt"
---
# TYPE-05 Wo ein Typ erwartet wird

> Ein Typ wird unter anderem erwartet am Parameter eines `defop` und einer Methode, am Ergebnis eines `defop`, an einem Feld im Konstruktor, am Payload eines Falls und an der anderen Zahl einer Rechnung (Satz 7).

Bestätigt als Z7 ([[ADR-0036]]). "Satz 7" ist der von [[ADR-0017]], als Regel [[NUM-07]]. Die Liste ist nicht abgeschlossen; an einem Port sagt es [[PORT-43]], und wie weit ein erwarteter Typ wirkt, sagen [[TYPE-01]] und [[TYPE-02]]. An jeder dieser Stellen ist ein Zahlliteral ohne Punkt ein `Float`, wo ein `Float` erwartet wird ([[NUM-08]]).

Am Parameter eines `defop`: Die `1` ist 1.0, das Ergebnis 2.0.

```fuga clean value=2.0
(defop doppelt [(x Float)] -> Float
  (* x 2.0))
(doppelt 1)
```

Am Ergebnis eines `defop`: Der Körper `1` ist 1.0.

```fuga clean value=1.0
(defop eins [(x Float)] -> Float
  1)
(eins 0.5)
```

Am Parameter einer Methode: `w` ist in `lerp` ein `Float`, die `1` also 1.0, und das Ergebnis ist 1.0 ([[FADE-18]]).

```fuga clean value=1.0
(lerp 0.0 1.0 1)
```

An einem Feld im Konstruktor und am Payload eines Falls ist die `1` ebenso ein `Float`:

```fuga clean open=library
(defrecord Punkt (x Float))
(Punkt :x 1)
```

```fuga clean open=library
(defenum Form (Kreis (r Float)) (Leer))
(Kreis 1)
```

Auf oberster Ebene ist ein solcher Ausdruck eine Deklaration ([[REC-15]]), und dort hält das Modell an. In einem `let` rechnet es; beide Werte sind 1.0:

```fuga clean value=1.0
(defrecord Punkt (x Float))
(let [p (Punkt :x 1)] p.x)
```

```fuga clean value=1.0
(defenum Form (Kreis (r Float)) (Leer))
(let [k (Kreis 1)]
  (match k
    ((Kreis r) r)
    ((Leer) 0.0)))
```

An der anderen Zahl einer Rechnung: In `(+ 1 0.5)` ist die `1` ein `Float`, und das Ergebnis ist 1.5:

```fuga clean value=1.5
(+ 1 0.5)
```

Ein Keyword hinter dem Namen eines Feldes ist ein Wert vom Typ `Keyword` ([[TYPE-19]]) und wird ebenso geprüft, im Konstruktor und in `with`:

```fuga finding=E-TYP-09@2,E-TYP-09@3
(defrecord P (k Int))
(let [p (P :k :b)
      q (with (P :k 1) :k :b)]
  p)
```

```fuga clean value=:c
(defrecord P (k Keyword))
(let [p (P :k :b)
      q (with p :k :c)]
  q.k)
```
