---
type: rule
id: GPU-29
title: "Etwas anlegen im GPU-Körper"
status: decided
source: "kern 9.2"
diagnostic: E-GPU-04
decisions:
  - "[[ADR-0058]]"
---
# GPU-29 Etwas anlegen im GPU-Körper

> etwas anlegen oder speichern im GPU-Körper (`Seq` in ein Feld)

Zeile 4 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-GPU-04`; der Ausweg ist `fold` oder ein Aggregat (F18, F81):

```fuga finding=E-GPU-04@1 size=2x1
(generate (rel 1.0) (fn [p] (sum (list p.uv.x p.uv.y))))
```

```fuga clean value=2x1[0.75;1.25] size=2x1
(generate (rel 1.0) (fn [p] (+ p.uv.x p.uv.y)))
```

Ebenso eine Liste in Klammern, `append` und ein Pool:

```fuga finding=E-GPU-04@1 size=2x1
(generate (rel 1.0) (fn [p] (sum [p.uv.x p.uv.y])))
```

```fuga finding=E-GPU-04@2
(let [ps (pool Float :capacity 2 :init (fn [i] 1.0))]
  (for-each [x ps] (count (append (pool Float :capacity 2 :domain :cpu) [x]))))
```

## Modell

```python
MADE = ('list', 'append', 'pool', 'iterate-all')    # what makes a collection


@rule('GPU-29')
def made_on_the_gpu(facts):
    bodies = gpu_bodies(facts)
    made = calls_of(facts, lambda head: head in MADE) + facts.notes.get('vectors', [])
    for line in sorted({line for node in made for line in reported(node, bodies)}):
        yield Finding('E-GPU-04', line, 'in einem GPU-Körper wird nichts angelegt; fold oder ein Aggregat')
```
