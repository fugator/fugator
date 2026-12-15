---
type: rule
id: TYPE-15
title: "Eine Liste ohne Größe"
status: decided
diagnostic: E-TYP-03
decisions:
  - "[[ADR-0063]]"
implementation: "`type_from` in [[54-types]], der Befund in [[TYPE-09]]"
---
# TYPE-15 Eine Liste ohne Größe

> Der Typ einer Liste trägt weder Größe noch Grenze.

N4 zu F3, Antwort A ([[ADR-0063]]). Eine Grenze an einer Liste ist kein Typ, `E-TYP-03` ([[TYPE-09]]), und die Meldung schlägt `bounded` vor:

```fuga finding=E-TYP-03@1
(defop summe [(xs (List Float :max 4))] -> Float (sum xs))
(summe (list 1.0))
```

Ebenso eine Größe:

```fuga finding=E-TYP-03@1
(defop summe [(xs (List Float 4))] -> Float (sum xs))
(summe (list 1.0))
```

Ohne beides ist der Typ gültig, und der Wert ist 3.0:

```fuga clean value=3.0
(defop summe [(xs (List Float))] -> Float (sum xs))
(summe (list 1.0 2.0))
```
