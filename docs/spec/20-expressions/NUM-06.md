---
type: rule
id: NUM-06
title: "Float, wo ein Int erwartet wird"
status: proposed
decisions:
  - "[[ADR-0017]]"
implementation: "`mismatch` in [[54-types]], der Befund in [[TYPE-04]], an einer Zelle in [[PREV-12]]"
---
# NUM-06 `Float`, wo ein `Int` erwartet wird

> Ein `Float`, wo ein `Int` erwartet wird, ist ein Fehler.

`range` nimmt eine Ganzzahl ([[COLL-01]]); mit `1.5` ist es ein Fehler, `E-TYP-09` ([[TYPE-04]]):

```fuga finding=E-TYP-09@1
(count (range 1.5))
```

Mit `2` ist der Wert 2:

```fuga clean value=2
(count (range 2))
```

Hier liest `(prev a 0)` die Zelle von `a`: Ihr Startwert ist 0, ihr Wert 1.5. Die 0 wird kein `Float`, weil `a` einer ist: Den Typ der Zelle bestimmt der Startwert allein, und als Startwert ist die 0 ein `Int` ([[PREV-07]], [[PREV-08]]). An `a` wird der Typ der Zelle erwartet ([[PREV-12]]); der Fehler heißt an einer Zelle `E-TYP-05`, gleich ob die Zelle vor oder nach dem Lesen geschrieben wird:

```fuga finding=E-TYP-05@2 ticks=1
(let [a 1.5
      b (prev a 0)]
  b)
```

```fuga finding=E-TYP-05@1 ticks=1
(let [b (prev a 0)
      a 1.5]
  b)
```

Ebenso in einem Teil, dessen Zustand in diesem Tick neu beginnt:

```fuga finding=E-TYP-05@3 ticks=1
(reset-when true
  (let [a 1.5
        b (prev a 0)]
    b))
```
