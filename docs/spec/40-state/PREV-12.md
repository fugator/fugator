---
type: rule
id: PREV-12
title: "Der Typ der Zelle an dem, was in sie kommt"
status: decided
diagnostic: E-TYP-05
decisions:
  - "[[ADR-0063]]"
---
# PREV-12 Der Typ der Zelle an dem, was in sie kommt

> An dem Ausdruck, dessen Wert ein `prev` in seine Zelle schreibt, wird der Typ der Zelle erwartet.

N5 zu P1 ([[ADR-0063]]); er beantwortet [[NR-45]] mit A. Ein `prev` auf einen Namen ist ein Gebrauch dieses Namens, der ihn mit dem Typ der Zelle braucht, wie ein Parameter ([[TYPE-02]]). Hier ist die Zelle ein `Float` ([[PREV-07]]), also auch `x` und die `1` ([[NUM-08]]):

```fuga clean value=0.5,1.0,1.0,1.0
(let [x 1
      y (prev x 0.5)]
  y)
```

Hat der Name schon einen anderen Typ, ist es ein Fehler, und sein Code ist `E-TYP-05`, auch wo [[NUM-05]] oder [[NUM-06]] ihn begründen:

```fuga finding=E-TYP-05@1
(let [a 1.5 b (prev a 0)] b)
```

Ebenso bei einem `Bool` und einer Zahl:

```fuga finding=E-TYP-05@2
(let [x 1
      y (prev x true)]
  y)
```

## Modell

```python
@rule('PREV-12')
def cell_type_expected(facts):
    return typed_findings(facts, 'E-TYP-05')
```
