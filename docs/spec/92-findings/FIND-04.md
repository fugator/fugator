---
type: rule
id: FIND-04
title: "Was hineingeht, bleibt offen"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`unread` in [[20-expressions]] notiert die Namen unter der Form, `settle` in [[54-types]] lässt ihren Typ offen"
---
# FIND-04 Was hineingeht, bleibt offen

> Eine Form, die der Prüfer nicht kennt, kann den Typ eines Namens festlegen, der unter ihr steht; dass sonst nichts ihn festlegt, ist dann kein Fehler.

Satz S1d ([[ADR-0109]]). Nimmt `punkte` eine `(List Float)`, ist das Programm richtig, so wie `(count (append xs [0.5]))` es ist. Darum kommt kein `E-TYP-01` ([[TYPE-13]]):

```fuga clean open=library
(let [xs (list)]
  (punkte xs))
```

Ebenso ein Literal: Mit einem `Float` als Parameter wäre die Zahl erlaubt ([[NUM-12]]):

```fuga clean open=library
(let [n 2147483648]
  (punkte n))
```

Was schon feststeht, legt die Form nicht anders fest. Den Typ einer Zelle bestimmt ihr Startwert allein ([[PREV-07]]), und dem leeren `(list)` hilft kein Gebrauch:

```fuga finding=E-TYP-01@1 open=library
(let [xs (prev xs (list))]
  (punkte xs))
```
