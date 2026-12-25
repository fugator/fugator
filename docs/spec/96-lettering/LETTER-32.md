---
type: rule
id: LETTER-32
title: "Ein Text allein"
status: decided
decisions:
  - "[[ADR-0161]]"
---
# LETTER-32 Ein Text allein

> Statt einer Sammlung nimmt `draw-text` auch ein `Layout`; das ist die Sammlung aus einem Element, dessen `text` es ist.

Satz N32 zu Karte K1 ([[ADR-0161]]):

```pycon
>>> picture('(draw-text (layout "a" :size 2.0))', 4, 2)
'4x2[0.0;1.0;1.0;0.0|0.0;1.0;1.0;0.0]'
```

Auch hier bekommt ein `fn` das Element, und dessen `text` ist der gesetzte Text, etwa um ihn an seinem rechten Rand auszurichten:

```pycon
>>> picture('(draw-text (layout "ab" :size 1.0) :at (fn [e] (let [breit (extent e.text)] (vec2 (- 2.0 (* 0.5 breit.x)) 0.5))))', 4, 2)
'4x2[0.0;0.0;1.0;1.0|0.0;0.0;0.0;0.0]'
```

Ob der erste Wert ein `Layout` ist, kann sich erst durch einen Aufruf zeigen:

```fuga clean size=4x2
(let [zeichne (fn [l] (draw-text l))]
  (zeichne (layout "a")))
```

## Modell

```python
ALONE = Con('OneText{}')          # no name a program writes
LIBRARY_RECORDS[ALONE.name] = {'text': LAYOUT}


def type_of_each(xs, node, t):
    """The type of what draw-text draws one by one."""
    out = t.var(node.line, left=WAITS)
    t.known(xs, lambda: t.becomes(ALONE if seen(xs, t) == LAYOUT else element_type(xs, node, t), out, node))
    return out


def each_text(xs, node):
    return [Record(ALONE.name, (('text', xs),))] if isinstance(xs, Layout) else elements(xs, node)
```
