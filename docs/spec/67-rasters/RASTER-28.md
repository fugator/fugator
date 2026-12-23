---
type: rule
id: RASTER-28
title: "Ein Wert auf der GPU als Größe"
status: decided
diagnostic: E-GPU-02
decisions:
  - "[[ADR-0058]]"
---
# RASTER-28 Ein Wert auf der GPU als Größe

> Ein Wert auf der GPU als Größe ist `E-GPU-02`.

Satz N34 zu P14 ([[ADR-0058]]): Größen liegen auf der CPU (kern 6.3 Nr. 1):

```fuga finding=E-GPU-02@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (generate (rel (mean a :else 0.0)) (fn [p] 1.0)))
```

```fuga finding=E-GPU-02@2 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (vox (count a) 1 1))
```

Über `readback` kommt der Wert auf die CPU und darf Größe sein ([[GPU-49]]):

```fuga clean value=2x2,4x4 size=4x4
(let [a (generate (rel 1.0) (fn [p] 1.0))]
  (rel (readback (mean a :else 0.0) 0.5)))
```

## Modell

```python
@rule('RASTER-28')
def size_on_the_gpu(facts):
    for node in facts.notes.get('rel', []) + facts.notes.get('vox', []) + facts.notes.get('pixels', []):
        if any(shown(a, facts) is not None for a in node.items[1:]):
            yield Finding('E-GPU-02', node.line, 'eine Größe liegt auf der CPU; ein Wert der GPU kommt nur über readback dorthin')
```
