---
type: rule
id: TYPE-03
title: "Zwei Gebräuche, zwei Typen"
status: decided
diagnostic: E-TYP-10
decisions:
  - "[[ADR-0036]]"
---
# TYPE-03 Zwei Gebräuche, zwei Typen

> Braucht ein Gebrauch einen Namen als `Float` und ein anderer als `Int`, ist das ein Fehler, der beide Stellen nennt.

Eine Folge von F1 B, bestätigt als Z13 ([[ADR-0036]]). Hier ist die Zelle von `a` nach [[PREV-08]] ein `Int`, also braucht `(+ (prev a 0) n)` in Zeile 2 `n` als `Int`; `(+ n 0.5)` in Zeile 3 braucht `n` als `Float`. Das ist ein Fehler, der die Zeilen 2 und 3 nennt:

```fuga finding=E-TYP-10@3
(let [n 2
      a (+ (prev a 0) n)
      b (+ n 0.5)]
  b)
```

Genannt werden der erste Gebrauch und der, der nicht passt, auch wenn dazwischen einer steht, der passt:

```pycon
>>> facts = gather(read('(let [n 2\n      a (+ (prev a 0) n)\n      c (+ (prev c 1) n)\n      b (+ n 0.5)]\n  b)'))
>>> [(f.code, f.line, f.text) for f in typing(facts).found.values()]
[('E-TYP-10', 4, "'n' wird in Zeile 2 und in Zeile 4 mit zwei Typen gebraucht")]
```

Mit `(prev a 0.0)` ist die Zelle ein `Float`; beide Gebräuche brauchen `n` als `Float`, und `b` ist in jedem Tick 2.5:

```fuga clean value=2.5
(let [n 2
      a (+ (prev a 0.0) n)
      b (+ n 0.5)]
  b)
```

Ein Zahlliteral ohne Punkt braucht keinen `Int` ([[NUM-08]]). In `(+ n 1)` legt der Gebrauch deshalb nichts fest; `n` ist wegen `(+ n 0.5)` ein `Float`, `a` ist 3.0 und `b` 2.5. Das ist kein Fehler:

```fuga clean value=2.5
(let [n 2
      a (+ n 1)
      b (+ n 0.5)]
  b)
```

## Modell

Den Befund findet der Prüfer der Typen ([[54-types]]); die Regel gibt ihn.

```python
@rule('TYPE-03')
def two_uses_two_types(facts):
    """A name two uses need with two types; both lines are named."""
    return typed_findings(facts, 'E-TYP-10')
```
