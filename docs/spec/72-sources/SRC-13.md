---
type: rule
id: SRC-13
title: "Eine untere Grenze über der oberen"
status: decided
decisions:
  - "[[ADR-0090]]"
diagnostic: E-QUELLE-01
---
# SRC-13 Eine untere Grenze über der oberen

> Ist bei `:range [lo hi]` `lo` größer als `hi`, meldet der Prüfer `E-QUELLE-01`.

Aus P4 ([[ADR-0090]]), als Satz N13. Liegt `lo` über `hi`, liegt jeder `:default` außerhalb, und auch [[SRC-12]] meldet `E-QUELLE-01`; jeder Satz meldet seinen Befund.

```fuga finding=E-QUELLE-01@1,E-QUELLE-01@1
(Control hell :default 0.5 :range [1 0])
```

Sind beide Grenzen gleich, ist der Bereich ein Wert:

```fuga clean value=0.0,0.0,0.0
(Control hell :default 0.0 :range [0 0])
(control hell)
```

## Modell

```python
@rule('SRC-13')
def range_reversed(facts):
    for node in facts.notes.get('controls', []):
        numbers = numbers_of(node, facts)
        if numbers is not None and numbers[1] is not None and numbers[1] > numbers[2]:
            yield Finding('E-QUELLE-01', node.line, f':range [{show_value(numbers[1])} {show_value(numbers[2])}]: '
                                                    f'die untere Grenze ist größer als die obere')
```
