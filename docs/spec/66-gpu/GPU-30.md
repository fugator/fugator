---
type: rule
id: GPU-30
title: "if oder match über ein Raster"
status: decided
source: "kern 9.2"
diagnostic: E-LIFT-01
decisions:
  - "[[ADR-0058]]"
---
# GPU-30 if oder match über ein Raster

> `if` oder `match` über ein Raster

Zeile 5 von kern 9.2 ([[ADR-0058]]), mit dem Code `E-LIFT-01`; der Ausweg ist `select` oder `generate` (F09, F78):

```fuga finding=E-LIFT-01@4 size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))
      b 1.0
      c 2.0]
  (if (< 0.5 a) b c))
```

```fuga clean value=2x2[1.0;1.0|1.0;1.0] size=2x2
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))
      b 1.0
      c 2.0]
  (select (< 0.5 a) b c))
```

Ein Wert auf der GPU als Bedingung ist es auf oberster Ebene ([[RASTER-39]]); im Körper eines `defop`, den ein Raster erreicht, ist dieselbe Bedingung ein Texel ([[RASTER-38]]):

```fuga clean value=2x2[1.0;1.0|2.0;2.0] size=2x2
(defop stufe [(x Float)] -> Float (if (< x 2.5) 1.0 2.0))
(let [a (generate (rel 1.0) (fn [p] (+ (* 2.0 p.uv.x) (- (* 4.0 p.uv.y) 0.5))))]
  (stufe a))
```

`match` kennt das Modell noch nicht (Kasten `patterns` in [[58-match]]). Was als Bedingung gilt, sagt [[RASTER-41]] auch für `when`, `every-when` und `reset-when`.

## Modell

```python
CONDITIONS = ('if', 'when', 'every-when', 'reset-when')


@rule('GPU-30')
def lifted_condition(facts):
    """A raster as the condition of if, when, every-when or reset-when; a value on the GPU only on the top level."""
    bodies = gpu_bodies(facts)
    for node in calls_of(facts, lambda head: head in CONDITIONS):
        found = shown(node.items[1], facts) if len(node.items) > 1 else None
        if found in (2, 3) or found == 0 and on_top(node, bodies):
            yield Finding('E-LIFT-01', node.line, 'eine Bedingung liegt auf der Ebene ihrer Form; pro Texel wählt select')
```
