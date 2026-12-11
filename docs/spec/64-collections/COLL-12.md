---
type: rule
id: COLL-12
title: "bounded schneidet nach n Elementen ab"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-12 `bounded` schneidet nach n Elementen ab

> `(bounded xs n)` schneidet nach n Elementen ab, und die Runtime warnt.

Der dritte Satz von Z10 ([[ADR-0052]]). Das Ergebnis ist eine `Seq` (kern 5.1):

```fuga clean value=[1|2]
(bounded [1 2 3] 2)
```

Hat `xs` nicht mehr als n Elemente, bleibt es, wie es ist:

```fuga clean value=[1|2|3]
(bounded [1 2 3] 5)
```

Die Warnung der Runtime zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]]). Was bei n unter null gilt, ist offen ([[NR-61]]).

Was `bounded` mit einem `Float` macht, sagen die Typen, und das Modell hält an:

```fuga clean open=signatures
(bounded [1 2 3] 1.5)
```

## Modell

```python
@form('bounded')
def eval_bounded(node, env, run):
    xs, n = [evaluate(a, env, run) for a in call_parts(node)[0]]
    if not isinstance(xs, Items) or not is_int(n):
        not_modelled('signatures', f'bounded mit {show_value(xs)} und {show_value(n)} in Zeile {node.line}')
    if n < 0:
        open_question('NR-61', f'bounded mit {n} in Zeile {node.line}')
    return as_seq(type(xs)(xs[:n]))
```
