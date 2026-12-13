---
type: rule
id: COLL-59
title: "min-of und max-of vergleichen im selben Baum"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-59 `min-of` und `max-of` vergleichen im selben Baum

> `min-of` und `max-of` vergleichen im selben Baum.

Der dritte Satz der Empfehlung zu P7 ([[ADR-0052]]); der Baum ist der aus [[COLL-52]]:

```fuga clean value=1
(min-of [3 1 2] :else 0)
```

```fuga clean value=3
(max-of [3 1 2] :else 0)
```

Am Baum hängt nur, welches von zwei gleichen Elementen herauskommt. Sind sie auch bitweise gleich, ist es dasselbe:

```fuga clean value=1.0
(min-of [2.0 1.0 1.0] :else 0.0)
```

Welches von zwei gleichen Elementen mit verschiedenen Bits herauskommt, wie 0.0 und -0.0, ist offen ([[NR-55]]).

## Modell

```python
def extreme(node, env, run, better):
    """min-of and max-of in the tree of sum; which of two equal elements with different values wins is open."""
    vs, kind, otherwise = aggregated(node, env, run)

    def pick(a, b):
        if apply_operator('<', [b, a]) if better == 'min' else apply_operator('<', [a, b]):
            return b
        if not apply_operator('<', [a, b] if better == 'min' else [b, a]) and show_value(a) != show_value(b):
            open_question('NR-55', f'{show_value(a)} und {show_value(b)} in Zeile {node.line}')
        return a
    return tree(vs, pick) if vs else otherwise


@form('min-of')
def eval_min_of(node, env, run):
    return extreme(node, env, run, 'min')


@form('max-of')
def eval_max_of(node, env, run):
    return extreme(node, env, run, 'max')
```
