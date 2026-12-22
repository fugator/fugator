---
type: rule
id: TYPE-26
title: "Falsch ist der Ausdruck, nicht die Form"
status: decided
decisions:
  - "[[ADR-0109]]"
implementation: "`expect` in [[54-types]]"
---
# TYPE-26 Falsch ist der Ausdruck, nicht die Form

> Passt ein Ausdruck nicht zu dem Typ, den seine Stelle erwartet, ist er falsch und nicht die Form, in der er steht.

Satz S4b zu P4 ([[ADR-0109]]); mit [[FIND-07]] steht der Befund in der Zeile, in der der Ausdruck beginnt. Bei einem Operator der Bibliothek:

```fuga finding=E-TYP-09@2
(+ 1
   true)
```

Bei einem eigenen Operator ebenso:

```fuga finding=E-TYP-09@3
(defop f [(x Int) (y Int)] -> Int (+ x y))
(f 1
   true)
```

Bei einer Form, die einen Record braucht, ebenso ([[REC-11]]):

```fuga finding=E-TYP-09@2
(with
  1
  :x 2)
```

Beginnt das Argument in der Zeile des Aufrufs, steht der Befund dort:

```fuga finding=E-TYP-09@1
(+ 1 true
   2)
```
