---
type: rule
id: FIND-14
title: "Ein Gebrauch, den der Prüfer nicht prüft"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`apart` in [[20-expressions]] notiert solche Gebräuche einer Form, `of_name` in [[54-types]] die eines Namens; `settle` lässt den Typ offen"
---
# FIND-14 Ein Gebrauch, den der Prüfer nicht prüft

> Ein Gebrauch eines Namens, den der Prüfer nicht prüft oder der wie ein Loch gilt, kann den Typ des Namens festlegen; dass sonst nichts ihn festlegt, ist dann kein Fehler.

Satz S5g aus dem Nachtrag des Pakets ([[ADR-0109]]). Er sagt von einem Gebrauch in einer falsch geschriebenen Form, die Namen bindet ([[FIND-10]]), und von einem Gebrauch, der schon seinen Befund hat ([[TYPE-23]]), was [[FIND-04]] von einer Form sagt, die das Modell nicht kennt. Ist das innere `let` repariert, legt das `append` den Typ der leeren Liste fest; `E-TYP-01` ([[TYPE-13]]) kommt darum nicht dazu:

```fuga finding=E-FORM-03@2
(let [xs (list)]
  (let [a] (append xs [1])))
```

Auch wer von dem Namen nur ein Feld nimmt ([[LET-07]]), gebraucht ihn; ob es dieses Feld gibt, prüft der Prüfer nach der Reparatur:

```fuga finding=E-FORM-03@2
(let [xs (list)]
  (let [a] xs.x))
```

Ebenso ein Literal, das nur als `Float` erlaubt wäre:

```fuga finding=E-FORM-03@2
(let [n 2147483648]
  (let [a] (+ n 0.5)))
```

`a` ist zweimal gebunden, und der Gebrauch gilt wie ein Loch. Heißt das zweite `a` anders, legt das `append` den Typ der Liste fest:

```fuga finding=E-NAME-02@1
(let [a (list) a [1]]
  (count (append a [1])))
```

```fuga finding=E-NAME-02@1
(let [a (None) a 2]
  (or-else a 1))
```

Braucht nichts den Namen, kann auch nichts seinen Typ festlegen:

```fuga finding=E-TYP-01@1,E-FORM-03@2
(let [xs (list)]
  (let [a] 1))
```

Auch in einer Definition an falscher Stelle ist `xs` ein Gebrauch, den der Prüfer nicht prüft:

```fuga finding=E-FORM-04@2
(let [xs (list)]
  (defop f [(y Int)] -> Int (count xs)))
```

```fuga finding=E-FORM-04@2
(let [xs (list)]
  (defrecord R (n xs)))
```

```fuga finding=E-FORM-04@2
(let [xs (list)]
  (definterface I [t] (m [(x t)] -> xs)))
```

Einen Namen, den die Definition selbst gibt, als Parameter oder als Feld, gebraucht sie dort nicht:

```fuga finding=E-TYP-01@1,E-FORM-04@2
(let [xs (list)]
  (defop f [(xs Int)] -> Int xs))
```

```fuga finding=E-TYP-01@1,E-FORM-04@2
(let [xs (list)]
  (defrecord R (xs Int)))
```

```fuga finding=E-TYP-01@1,E-FORM-04@2
(let [f (list)]
  (defop f [] -> Int 1))
```

Was schon feststeht, bleibt ein Fehler: `n` ist eine Zahl, was auch immer `(if n 2)` werden soll, und eine Zahl hat kein Feld ([[REC-04]]):

```fuga finding=E-FORM-02@2,E-TYP-11@3
(let [n 1
      a (if n 2)]
  n.x)
```
