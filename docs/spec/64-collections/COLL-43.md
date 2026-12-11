---
type: rule
id: COLL-43
title: "iterate macht höchstens :max Schritte"
status: decided
decisions:
  - "[[ADR-0052]]"
---
# COLL-43 `iterate` macht höchstens `:max` Schritte

> Ist die Schrittzahl von `iterate` größer als `:max`, macht es `:max` Schritte, und die Runtime warnt.

N8 ([[ADR-0052]], P1). Das Beispiel aus dem Dokument bei n = 10:

```fuga clean value=256
(let [n 10]
  (iterate 1 n (fn [s i] (* s 2)) :max 8))
```

Ist die Schrittzahl nicht größer, gilt sie:

```fuga clean value=8
(let [n 3]
  (iterate 1 n (fn [s i] (* s 2)) :max 8))
```

Die Warnung der Runtime zeigt das Modell nicht (Kasten `warnings` in [[20-expressions]]). Was bei `:max` unter null gilt, ist offen ([[NR-61]]).

Eine Schrittzahl ist eine ganze Zahl; was ein `Float` dort ist, sagen die Typen, und das Modell hält an:

```fuga clean open=signatures
(iterate 1 2.5 (fn [s i] s))
```

## Modell

```python
def steps(node, n, env, run):
    """How many steps: below zero like zero, beyond :max only :max."""
    options = call_parts(node)[1]
    limit = evaluate(options[':max'], env, run) if ':max' in options else None
    if not is_int(n) or (limit is not None and not is_int(limit)):
        not_modelled('signatures', f'{node.items[0].text} in Zeile {node.line} mit {show_value(n)} Schritten')
    if limit is not None and limit < 0:
        open_question('NR-61', f':max {limit} in Zeile {node.line}')
    return max(n, 0) if limit is None else min(max(n, 0), limit)
```
