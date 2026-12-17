---
type: rule
id: TYPE-14
title: "Eine Größe nur im Typ der Bibliothek"
status: decided
decisions:
  - "[[ADR-0063]]"
implementation: "`type_from` in [[54-types]]: An einem Typ, den das Modell oder das Programm kennt, ist eine Größe `E-TYP-03` ([[TYPE-09]]); an jedem anderen großgeschriebenen hält das Modell an"
---
# TYPE-14 Eine Größe nur im Typ der Bibliothek

> Eine Größe steht nur im Typ der Bibliothek, der eine braucht, als ganze Zahl im Text, und zwei Größen sind zwei Typen.

N3 zu F3, Antwort A ([[ADR-0063]]). Welche Typen der Bibliothek eine Größe brauchen, sagt die Bibliothek; das Modell kennt keinen davon und hält an jedem großgeschriebenen Typ mit Argumenten an, den weder es noch das Programm kennt (Kasten `library` in [[20-expressions]]). Nach dem Satz wäre `(Array Float 8)`, wo `(Array Float 9)` erwartet wird, `E-TYP-09` ([[TYPE-04]]); das Modell hält an `Array` an:

```fuga clean open=library
(defop f [(xs (Array Float 9))] -> Float 1.0)
(defop g [(xs (Array Float 8))] -> Float (f xs))
```

Ob die Größe als ganze Zahl im Text steht, zeigt sich erst an einem Typ der Bibliothek, der eine braucht; das Modell kennt keinen und hält an `Array` an, auch wenn dort ein Name steht:

```fuga clean open=library
(defop f [(xs (Array Float n))] -> Float 1.0)
1.0
```

Ein Typ, den das Modell kennt, braucht keine Größe; mit einer ist er kein Typ ([[TYPE-09]]):

```fuga finding=E-TYP-03@1
(defop f [(x (Float 4))] -> Float x)
(f 1.0)
```

Ebenso ein Record des Programms:

```fuga finding=E-TYP-03@2
(defrecord P (x Float))
(defop f [(p (P 4))] -> Float p.x)
(f (P :x 1.0))
```

Was eine Liste mit Größe ist, sagt [[TYPE-15]].
