---
type: rule
id: DATA-30
title: "`at!`"
status: decided
decisions:
  - "[[ADR-0112]]"
---
# DATA-30 `at!`

> `(at! xs i)` ist das Element am Platz `i` der Liste `xs`, von 0 an gezählt, und scheitert, wenn es den Platz nicht gibt.

Satz N45 zu W5 ([[ADR-0112]]). Den Platz gibt es:

```fuga clean value=20
(at! [10 20 30] 1)
```

```fuga clean value=2
(+ 1 (at! [1 2] 0))
```

Gibt es ihn nicht, scheitert `at!` (NE3), und was dann geschieht, kennt das Modell noch nicht (Kasten `failure` in [[50-fn]]):

```fuga clean open=failure
(at! [10 20 30] -1)
```

In einem GPU-Körper ist es ein Fehler wie jedes `!` ([[GPU-19]]); die Liste, die der Körper hier anlegt, ist dazu `E-GPU-04` ([[GPU-41]]):

```fuga finding=E-GPU-04@1,E-GPU-05@1 size=2x1
(generate (rel 1.0) (fn [p] (at! [0.5 0.25] 0)))
```

## Modell

```python
data_signature('at!', [LIST_T, INT], T)


@form('at!')
def eval_at_or_fail(node, env, run):
    xs, i = library_values('at!', node, env, run)
    found = elements(xs, node)
    if not 0 <= i < len(found):
        not_modelled('failure', f'at! in Zeile {node.line} am Platz {i} einer Liste mit {len(found)} Elementen')
    return found[i]
```
