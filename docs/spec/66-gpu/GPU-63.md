---
type: rule
id: GPU-63
title: "Zustand über einer Seq im GPU-Körper"
status: decided
diagnostic: E-GPU-15
decisions:
  - "[[ADR-0058]]"
---
# GPU-63 Zustand über einer Seq im GPU-Körper

> Zustand im Körper eines `for-each` über eine `Seq` ist in einem GPU-Körper `E-GPU-15`.

Folgerung Z9 ([[ADR-0058]]); [[COLL-07]] sagt: „Zustand im Körper hängt am Index und geht nur auf der CPU.“ Das Beispiel zu Z9, mit `ps` einem Pool auf der GPU:

```fuga finding=E-GPU-15@3
(let [ps (pool Float :capacity 2 :init (fn [i] 1.0))]
  (for-each [t ps]
    (fold 0 (for-each [i (range 4)] (let [n (+ (prev n 0) 1)] n)) (fn [s x] (+ s x)))))
```

Über einen Pool mit `:domain :cpu` ist es erlaubt:

```fuga clean value=<4|4>,<8|8>
(let [ps (pool Float :capacity 2 :domain :cpu :init (fn [i] 1.0))]
  (for-each [t ps]
    (fold 0 (for-each [i (range 4)] (let [n (+ (prev n 0) 1)] n)) (fn [s x] (+ s x)))))
```

## Modell

```python
@rule('GPU-63')
def state_over_a_seq_on_the_gpu(facts):
    bodies = gpu_bodies(facts)
    for node in facts.notes.get('for-eachs', []):
        if 'seq' in kinds_in(node, facts) and has_state(node, facts):
            for line in reported(node, bodies):
                yield Finding('E-GPU-15', line, 'Zustand im Körper eines for-each über eine Seq geht nur auf der CPU')
```
