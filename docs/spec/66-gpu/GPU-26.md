---
type: rule
id: GPU-26
title: ":key am for-each über einen GPU-Pool"
status: decided
diagnostic: E-GPU-01
decisions:
  - "[[ADR-0058]]"
  - "[[ADR-0080]]"
---
# GPU-26 :key am for-each über einen GPU-Pool

> Ein `:key` am `for-each` über einen GPU-Pool ist ein Fehler.

Der Wortlaut steht so in [[ADR-0080]] (Karte 6) und sagt als ganzer Satz, was hier vorher stand: „`:key` am `for-each` über einen GPU-Pool“, mit der Quelle kern 9.2. Wo die Erläuterung von Quelle oder Wortlaut spricht, meint sie diesen alten Wortlaut.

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
        if ':key' in each_parts(node)[1] and pools_in_each(node, facts)[0] in ('gpu-pool', 'either-pool'):      # on the CPU it is E-SAMMLUNG-03 (FIND-18)
            yield Finding('E-GPU-01', node.line, ':key über einem Pool auf der GPU; dort gelten Platz und Generation')
```
