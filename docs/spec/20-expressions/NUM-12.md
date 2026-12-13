---
type: rule
id: NUM-12
title: "Int-Literal außerhalb des Bereichs"
status: proposed
decisions:
  - "[[ADR-0017]]"
---
# NUM-12 `Int`-Literal außerhalb des Bereichs

> Ein Zahlliteral vom Typ `Int` außerhalb von −2147483648 bis 2147483647 ist ein Fehler.

Das kleinste `Int` lässt sich als Literal schreiben:

```fuga clean value=-2147483648
-2147483648
```

Bei einem Literal ohne Punkt hängt es an [[NUM-08]]: Wo ein `Float` erwartet wird, ist `2147483648` die Zahl 2147483648.0, sonst ein Fehler. Das Modell weiß nicht, was erwartet wird, und hält an (Kasten `signatures` in [[20-expressions]]), auch in einem Zweig, der nie läuft. Einen eigenen Fehlercode bekommt der Satz, sobald das Modell Typen kennt.

```fuga clean open=signatures
2147483648
```

```fuga clean open=signatures
-2147483649
```

```fuga clean open=signatures
(if false 2147483648 0)
```

## Modell

```python
def literal_in_range(node, facts):
    """A literal without a point outside the range of Int; whether a Float is expected there, only the types know."""
    if '.' not in node.text and not INT_MIN <= integer(node.text) <= INT_MAX:
        leave_open(facts, 'signatures', f'Literal {node.text}: ob hier ein Float erwartet wird, sagen die Typen')
```
