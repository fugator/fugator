---
type: rule
id: STATES-24
title: "Nicht auf der GPU"
status: decided
decisions:
  - "[[ADR-0145]]"
diagnostic: E-AUTOMAT-02
---
# STATES-24 Nicht auf der GPU

> Ein `states` in einem GPU-Körper ist `E-AUTOMAT-02`.

S19 des Pakets ([[ADR-0145]], R1). Ein Automat je Pixel hieße Zustand und Zeit je Pixel, wie bei einem Ablauf ([[STEP-36]]). Im Delegate eines `generate` ist er außerdem Zustand ([[FN-02]], [[RASTER-14]]):

```fuga finding=E-AUTOMAT-02@2,E-LIFT-02@2,E-REIN-01@2 size=2x1
(defenum Z (A) (B))
(generate (rel 1.0) (fn [p] (match (states (A) ((A) (to (B) :when true))) ((A) 0.0) ((B) 1.0))))
```

Daneben gerechnet und in den Körper gegeben geht es:

```fuga clean size=2x1
(defenum Z (A) (B))
(let [x (match (states (A) ((A) (to (B) :when true))) ((A) 0.0) ((B) 1.0))]
  (generate (rel 1.0) (fn [p] x)))
```

## Modell

```python
@rule('STATES-24')
def states_on_gpu(facts):
    bodies = gpu_bodies(facts) if facts.notes.get('states') else []
    for node in facts.notes.get('states', []):
        for line in reported(node, bodies):
            yield Finding('E-AUTOMAT-02', line, 'ein states in einem GPU-Körper')
```
