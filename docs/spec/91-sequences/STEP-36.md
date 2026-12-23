---
type: rule
id: STEP-36
title: "Nicht auf der GPU"
status: decided
decisions:
  - "[[ADR-0134]]"
diagnostic: E-ABLAUF-01
---
# STEP-36 Nicht auf der GPU

> Ein Ablauf in einem GPU-Körper ist `E-ABLAUF-01`.

S36 des Pakets ([[ADR-0134]], P13). Ein Ablauf je Pixel hieße Zustand und Zeit je Pixel, und `Duration` liegt nicht auf der GPU. Im Delegate eines `generate` ist er außerdem Zustand, wie es ein `prev` dort wäre ([[GPU-49]], [[FN-11]]):

```fuga finding=E-ABLAUF-01@1,E-LIFT-02@1,E-REIN-01@1
(generate (vox 2 1 1) (fn [p] (do (sequence (wait 1.0)) 1.0)))
```

```fuga clean
(generate (vox 2 1 1) (fn [p] (do (nothing) 1.0)))
```

## Modell

```python
@rule('STEP-36')
def sequence_on_gpu(facts):
    bodies = gpu_bodies(facts) if facts.notes.get('sequences') else []
    for s in facts.notes.get('sequences', []):
        for line in reported(s, bodies):
            yield Finding('E-ABLAUF-01', line, 'ein Ablauf in einem GPU-Körper')
```
