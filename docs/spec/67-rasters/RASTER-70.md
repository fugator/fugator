---
type: rule
id: RASTER-70
title: ":resize an einer Zelle"
status: decided
decisions:
  - "[[ADR-0104]]"
---
# RASTER-70 `:resize` an einer Zelle

> `(prev e start :resize r)` nennt, wie die Zelle umrechnet, wenn sich die Größe eines Rasters in ihr ändert: `r` ist `:nearest` oder `:reset`.

Satz S22 aus F9 ([[ADR-0104]], ohne Karte; beantwortet [[NR-82]]). Sonst ist es ein `prev` wie jedes ([[PREV-01]]); bleibt die Größe gleich, ändert `:resize` nichts. Bei 2 × 1:

```fuga clean value=2x1[0.25;0.75] size=2x1
(let [s (prev s (generate (rel 1.0) (fn [p] p.uv.x)) :resize :nearest)]
  s)
```

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[3.0;3.0] ticks=3 size=2x1
(let [s (+ (prev s (generate (rel 1.0) (fn [p] 0.0)) :resize :reset) 1.0)]
  s)
```

Ohne `:resize` ist es dasselbe:

```fuga clean value=2x1[1.0;1.0],2x1[2.0;2.0],2x1[3.0;3.0] ticks=3 size=2x1
(let [s (+ (prev s (generate (rel 1.0) (fn [p] 0.0))) 1.0)]
  s)
```

Wie die Zelle mit `:nearest` und mit `:reset` umrechnet, sagen [[RASTER-71]] und [[RASTER-72]]; im Modell hat ein Lauf eine Bezugsgröße, darum zeigt es [[RASTER-77]] mit einer Funktion. Was hinter `:resize` sonst stehen kann, sagt [[RASTER-73]].

## Modell

Der Prüfer und das Modell lesen ein `prev` mit `:resize` als das `prev` ohne die Angabe, an derselben Stelle, und merken sich, wo `:resize` steht. Ein Wert hinter `:resize`, der kein Keyword ist, wird gelesen wie jeder Ausdruck.

```python
def without_resize(node):
    """A prev with :resize as the prev without it, at the same place; any other node as it is."""
    if len(node.items) == 5 and text_of(node.items[3]) == ':resize':
        return Seq(node.open, node.items[:3], node.line, node.path)
    return node


def scanning_resize(original):
    def scan_prev(node, scope, owner, facts):
        if without_resize(node) is not node:
            facts.note('resizes', node)
            if not is_keyword(node.items[4]):
                scan(node.items[4], scope, owner, facts)
        original(without_resize(node), scope, owner, facts)
    return scan_prev


def holds_raster(value):
    """Does a raster lie in the value: the value itself, an item of a list or a field of a record?"""
    if isinstance(value, Raster):
        return True
    if isinstance(value, Items):
        return any(holds_raster(v) for v in value)
    return any(holds_raster(v) for _, v in getattr(value, 'fields', ()))


def evaluating_resize(original):
    def eval_prev(node, env, run):
        value = original(without_resize(node), env, run)
        if without_resize(node) is not node and not holds_raster(value):
            not_modelled('raster-signatures', f'prev in Zeile {node.line} mit :resize über {show_value(value)}: dass in der Zelle kein Raster liegt, sah der Prüfer nicht')
        return value
    return eval_prev


SCANNERS['prev'] = scanning_resize(SCANNERS['prev'])
TYPERS['prev'] = (lambda original: lambda node, t: original(without_resize(node), t))(TYPERS['prev'])
FORMS['prev'] = evaluating_resize(FORMS['prev'])
```
