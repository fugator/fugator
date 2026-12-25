---
type: rule
id: STATE-07
title: "Über einem Raster"
status: decided
diagnostic: E-LIFT-02
decisions:
  - "[[ADR-0113]]"
---
# STATE-07 Über einem Raster

> Über einem Raster sind `changed?` und `debounce` `E-LIFT-02`.

Satz N7 zu W2 ([[ADR-0113]]). Beide vergleichen, was auf der CPU liegt; eine Antwort über einen Wert der GPU gäbe es erst nach einem `readback`.

```fuga finding=E-LIFT-02@1 size=2x1
(changed? (generate (rel 1.0) (fn [p] 1.0)))
```

```fuga finding=E-LIFT-02@1 size=2x1
(debounce (generate (rel 1.0) (fn [p] 1.0)) 0.5)
```

Auch ein Raster mit null Dimensionen ist eines ([[GPU-02]]):

```fuga finding=E-LIFT-02@2
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (changed? (count ps)))
```

Mit einem `readback` dazwischen liegt der Wert auf der CPU ([[GPU-49]]):

```fuga clean value=false,true,false
(let [ps (pool Float :capacity 2 :init (fn [i] 0.5))]
  (changed? (readback (count ps) 0)))
```

Eine Liste, die ein `for-each` anlegt, ist kein Raster:

```fuga clean value=false,true,true
(let [t (+ (prev t 0) 1)]
  (changed? (for-each [p [1 2]] (* p t))))
```

`rising`, `falling` und `time-true` nehmen ein `Bool` und müssten über ein Raster geliftet werden; das ist derselbe Fehler nach [[GPU-31]] ([[STATE-02]]):

```fuga finding=E-LIFT-02@1 size=2x1
(time-true (generate (rel 1.0) (fn [p] (< 0.5 p.uv.x))))
```

```fuga finding=E-LIFT-02@1 size=2x1
(falling (generate (rel 1.0) (fn [p] (< 0.5 p.uv.x))))
```

Über einem Pool auf der GPU und über einem Wert, in dem ein Raster oder ein solcher Pool steckt, sind `changed?` und `debounce` derselbe Fehler ([[STATE-41]]).

## Modell

```python
def over(facts, *heads):
    """Each call of one of these operators with its first argument."""
    return [(node, node.items[1]) for node, what in facts.notes.get('state-calls', []) if node.items[0].text in heads and len(node.items) > 1]


@rule('STATE-07')
def state_over_raster(facts):
    """Also over one with no dimension; for the operators that take a Bool it is GPU-31."""
    for node, x in over(facts, 'rising', 'falling', 'time-true', 'changed?', 'debounce'):
        t = typing(facts)
        if shape(t.types.get(x.path, ANY)):
            yield Finding('E-LIFT-02', node.line, f'{node.items[0].text} über einem Raster; ein Operator mit Zustand wird nicht geliftet')
```
