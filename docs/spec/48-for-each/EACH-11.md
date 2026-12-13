---
type: rule
id: EACH-11
title: "Hinweis bei :wrap an nur einer Sammlung"
status: decided
diagnostic: W-HINWEIS-06
decisions:
  - "[[ADR-0052]]"
---
# EACH-11 Hinweis bei `:wrap` an nur einer Sammlung

> `check` gibt einen Hinweis, wenn `:wrap` bei nur einer Sammlung steht (`W-HINWEIS-06`).

Der zweite Teil des dritten Satzes von Z7 ([[ADR-0052]]), aus W4 Regel 6. Z7 sagt beide Hinweise in einem Satz; die Regeln trennen ihn, weil jeder Hinweis für sich gegeben wird. Den ersten Teil sagt [[COLL-54]].

```fuga finding=W-HINWEIS-06@1 value=[1|2]
(for-each [x [1 2] :wrap true] x)
```

Mit zwei Sammlungen gibt es keinen Hinweis:

```fuga clean value=[4|6]
(for-each [x [1 2] y [3 4] :wrap true] (+ x y))
```

## Modell

```python
@rule('EACH-11')
def wrap_alone(facts):
    for node in facts.notes.get('for-eachs', []):
        pairs, options, body = each_parts(node)
        if ':wrap' in options and len(pairs) == 1:
            yield Finding('W-HINWEIS-06', node.line, ':wrap bei nur einer Sammlung')
```
