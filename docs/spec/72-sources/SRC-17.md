---
type: rule
id: SRC-17
title: ":slew braucht :range und eine Zeit über 0"
status: decided
decisions:
  - "[[ADR-0090]]"
diagnostic: E-QUELLE-02
---
# SRC-17 `:slew` braucht `:range` und eine Zeit über 0

> Steht `:slew` ohne `:range` oder ist `t` nicht größer als 0, meldet der Prüfer `E-QUELLE-02`.

Aus F4, Antwort A ([[ADR-0090]], Karte K3), als Satz N17: Ohne `:range` gibt es keinen Schritt ([[SRC-14]]), und mit `t` nicht über 0 auch nicht. `:slew` an einem Control, dessen `:default` kein `Float` ist, hält am Kasten `library` an ([[72-sources]]); im Korpus steht `:slew` nur in SZ-16, an einem `Float`.

```fuga finding=E-QUELLE-02@1
(Control w :default 0.0 :slew 0.2)
```

```fuga finding=E-QUELLE-02@1
(Control w :default 0.0 :range [0 1] :slew 0)
```

```fuga finding=E-QUELLE-02@1
(Control w :default 0.0 :range [0 1] :slew (let [f (fn [k] (* k 2)) t -0.5] t))
```

```fuga clean value=0.0,0.0,0.0
(Control w :default 0.0 :range [0 1] :slew 0.2)
(control w)
```

## Modell

```python
@rule('SRC-17')
def slew_without_range(facts):
    for node in facts.notes.get('controls', []):
        pairs = read_parts(node, 1)[1]
        if option(pairs, ':slew') is None:
            continue
        numbers = numbers_of(node, facts)
        if option(pairs, ':range') is None:
            yield Finding('E-QUELLE-02', node.line, ':slew ohne :range')
        elif numbers is not None and not numbers[3] > 0:
            yield Finding('E-QUELLE-02', node.line, f':slew {show_value(numbers[3])} ist nicht größer als 0')
```
