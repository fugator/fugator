---
type: rule
id: SCORE-38
title: "Eine Partitur auf der GPU"
status: decided
decisions:
  - "[[ADR-0195]]"
diagnostic: E-GPU-04
---
# SCORE-38 Eine Partitur auf der GPU

> Im GPU-Körper gilt eine Partitur wie eine Liste wechselnder Länge.

Aus dem Dokument des Pakets ([[ADR-0195]]), wie eine Animation ([[ANIM-24]]). Eingefangen ist sie `E-GPU-04`, als Feld `E-GPU-03`:

```fuga finding=E-GPU-04@2 size=2x1
(let [s (score [(clip 1.0 (seconds 0))])]
  (generate (rel 1.0) (fn [p] (play s (seconds 1) (fn [x t] x) :else 0.0))))
```

```fuga finding=E-GPU-03@2 size=2x1
(defrecord Buch (abend (Score Float)) (stark Float))
(let [b (Buch :abend (score Float) :stark 1.0)] (generate (rel 1.0) (fn [p] (let [s b.abend] p.uv.x))))
```

Gelesen wird sie auf der CPU, und was `play` gibt, geht in den Körper:

```fuga clean value=2x1[0.25;0.75] size=2x1
(let [s (score [(clip 1.0 (seconds 0))])
      v (play s (seconds 1) (fn [x t] x) :else 0.0)]
  (generate (rel 1.0) (fn [p] (* v p.uv.x))))
```

## Modell

```python
@rule('SCORE-38')
def score_on_the_gpu(facts):
    return on_the_gpu_as_a_list(facts, SCORE, 'eine Partitur')
```
