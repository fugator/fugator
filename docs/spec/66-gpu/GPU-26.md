---
type: rule
id: GPU-26
title: ":key am for-each über einen GPU-Pool"
status: decided
source: "kern 9.2"
diagnostic: E-GPU-01
decisions:
  - "[[ADR-0058]]"
---
# GPU-26 :key am for-each über einen GPU-Pool

> `:key` am `for-each` über einen GPU-Pool

Zeile 1 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-01`; der Ausweg in der Meldung ist Platz und Generation (F14):

```fuga finding=E-GPU-01@2
(let [ps (pool Int :capacity 4)]
  (for-each [t ps :key t] (prev t 0)))
```

Ohne `:key` geht es:

```fuga clean value=gpu<_|_|_|_>
(let [ps (pool Int :capacity 4)]
  (for-each [t ps] t))
```

## Modell

```python
@rule('GPU-26')
def key_on_the_gpu(facts):
    for node in facts.notes.get('for-eachs', []):
        if ':key' in each_parts(node)[1] and kinds_in(node, facts)[0] == 'gpu-pool':
            yield Finding('E-GPU-01', node.line, ':key über einem Pool auf der GPU; dort gelten Platz und Generation')
```
