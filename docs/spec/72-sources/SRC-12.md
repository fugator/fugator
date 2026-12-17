---
type: rule
id: SRC-12
title: "Ein :default außerhalb von :range"
status: decided
decisions:
  - "[[ADR-0090]]"
diagnostic: E-QUELLE-01
---
# SRC-12 Ein `:default` außerhalb von `:range`

> Liegt der `:default` eines Controls außerhalb seines `:range`, meldet der Prüfer `E-QUELLE-01`.

Aus P4 ([[ADR-0090]]), als Satz N12. Den `:default` und die Grenzen rechnet der Prüfer, wo ihre Typen passen und nichts liest ([[NR-73]]); `numbers_of` in [[72-sources]]. Im Korpus liegt kein `:default` außerhalb seines Bereichs.

```fuga finding=E-QUELLE-01@1
(Control hell :default 1.5 :range [0 1])
```

Der `:default` ist ein Ausdruck, der nur rechnet; 1.5 liegt außerhalb:

```fuga finding=E-QUELLE-01@1
(Control hell :default (* 2.0 0.75) :range [0 1])
```

Auf einer Grenze liegt er im Bereich:

```fuga clean value=1.0,1.0,1.0
(Control hell :default 1.0 :range [0 1])
(control hell)
```

## Modell

```python
@rule('SRC-12')
def default_outside_range(facts):
    for node in facts.notes.get('controls', []):
        numbers = numbers_of(node, facts)
        if numbers is not None and numbers[1] is not None and not numbers[1] <= numbers[0] <= numbers[2]:
            yield Finding('E-QUELLE-01', node.line, f'der :default {show_value(numbers[0])} liegt außerhalb von '
                                                    f':range [{show_value(numbers[1])} {show_value(numbers[2])}]')
```
