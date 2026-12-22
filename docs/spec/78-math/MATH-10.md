---
type: rule
id: MATH-10
title: "`asin`, `acos` und `atan`"
status: decided
decisions:
  - "[[ADR-0107]]"
implementation: "Der Prüfer prüft die Typen; im Lauf gibt das Modell außerhalb des Bereichs NaN ([[MATH-15]]) und hält sonst an [[NR-77]] an."
---
# MATH-10 `asin`, `acos` und `atan`

> `(asin x)`, `(acos x)` und `(atan x)` sind der Winkel im Bogenmaß, dessen Sinus, Kosinus und Tangens die `Float` `x` ist, bei `asin` und `atan` von −π/2 bis π/2, bei `acos` von 0 bis π.

Satz N9 zu Karte 1 und W1 ([[ADR-0107]]), mit der Antwort A der Karte 1. Der Bereich ist der des genauen Werts; gerundet kann das Ergebnis eine Stelle darüber liegen, wie `pi` über π ([[MATH-07]]). Unter der Antwort 1 von [[NR-77]] wäre `(asin 0.5)` 0.52359879.

```fuga clean open=NR-77
(asin 0.5)
```

```fuga clean open=NR-77
(acos 1.0)
```

`atan` nimmt jede Zahl:

```fuga clean open=NR-77
(atan 1000.0)
```

```fuga finding=E-TYP-09@1
(atan (floor-int 2.5))
```

Außerhalb von −1 bis 1 geben `asin` und `acos` NaN ([[MATH-15]]):

```fuga clean open=non-finite
(acos 2.0)
```

## Modell

```python
TYPERS['asin'] = TYPERS['acos'] = TYPERS['atan'] = lambda node, t: floats(node.items[0].text, node, t, 1)


@form('asin')
@form('acos')
@form('atan')
def eval_inverse(node, env, run):
    head = node.items[0].text
    args = library_values(head, node, env, run)
    nan_outside(head, node, args)
    bits_open(head, node, *args)
```
