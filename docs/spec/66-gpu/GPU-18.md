---
type: rule
id: GPU-18
title: "Was scheitern kann, ist im GPU-Körper E-GPU-05"
status: decided
decisions:
  - "[[ADR-0058]]"
---
# GPU-18 Was scheitern kann, ist im GPU-Körper E-GPU-05

> `!`, `raise`, `catch` und `try` in einem GPU-Körper sind `E-GPU-05`.

Satz N4 zu F2 ([[ADR-0058]]). Für `catch` sagt NE3 Nr. 3 nur „in einem GPU-Körper steht es nicht“; der Code für `catch` und `try` ist neu. Was scheitern kann, sind `raise` und die Formen mit `!` (kern 9.4); das Modell kennt keine von ihnen und hält an (Kasten `failure` in [[50-fn]], Kasten `library` in [[20-expressions]]):

```pycon
>>> facts = gather(read('(generate (rel 1.0) (fn [p] (raise 1.0)))'))
>>> [(f.code, f.line) for f in RULES['GPU-18'](facts)], facts.undetermined
([('E-GPU-05', 1)], ['library: Operator raise in Zeile 1'])
```

```pycon
>>> facts = gather(read('(generate (rel 1.0) (fn [p] (try (div! 1.0 p.uv.x))))'))
>>> [(f.code, f.line) for f in RULES['GPU-18'](facts)], facts.undetermined
([('E-GPU-05', 1)], ['library: Operator try in Zeile 1'])
```

```pycon
>>> facts = gather(read('(generate (rel 1.0) (fn [p] (catch 1.0)))'))
>>> [(f.code, f.line) for f in RULES['GPU-18'](facts)], facts.undetermined
([('E-GPU-05', 1)], ['library: Form catch in Zeile 1'])
```

Außerhalb eines GPU-Körpers meldet der Prüfer nichts:

```fuga clean open=library
(div! 1.0 2.0)
```

## Modell

```python
def fails(head):
    """raise, catch, try and the forms with ! (kern 9.4: kann scheitern)."""
    return head in ('raise', 'catch', 'try') or head.endswith('!')


@rule('GPU-18')
def failing_on_the_gpu(facts):
    bodies = gpu_bodies(facts)
    for line in sorted({line for node in calls_of(facts, fails) for line in reported(node, bodies)}):
        yield Finding('E-GPU-05', line, 'in einem GPU-Körper scheitert nichts')
```
