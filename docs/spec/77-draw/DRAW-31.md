---
type: rule
id: DRAW-31
title: "GPU-Slots"
status: decided
decisions:
  - "[[ADR-0094]]"
---
# DRAW-31 GPU-Slots

> Ein Slot je Instanz auf der GPU, je Eckpunkt oder je Pixel ist ein GPU-Slot im Sinn von [[GPU-05]]; ein Slot je Instanz auf der CPU ist kein GPU-Körper.

Satz N22, aus N15 von [[ADR-0092]] ([[ADR-0094]], P6). `:fragment` ist ein GPU-Slot und damit ein GPU-Körper: Eine Kurve, die er einfängt, ist dort `E-GPU-03` ([[GPU-24]]), und eine Liste liest er nur, wenn ihre Länge feststeht ([[GPU-41]]):

```fuga finding=E-GPU-03@3 size=2x2
(let [k (curve [(vec2 0.0 0.0)])
      m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])]
  (draw m :fragment (fn [f i] (let [j k] (rgb 1.0 1.0 1.0)))))
```

```fuga finding=E-GPU-04@3 size=2x2
(let [breiten (append [0.5] [1.0])
      m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])]
  (draw m :fragment (fn [f i] (rgb (fold 0.0 breiten (fn [a b] (+ a b))) 0.0 0.0))))
```

Auch wenn ein `let` den Slot an einen Namen bindet; der Befund steht dann, wie beim Delegate von `generate` ([[67-rasters]]), dort, wo der Körper die Kurve einfängt:

```fuga finding=E-GPU-03@3 size=2x2
(let [k (curve [(vec2 0.0 0.0)])
      m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])
      g (fn [v i] (let [j k] v))]
  (draw m :vertex g :fragment (fn [f i] (rgb 1.0 1.0 1.0))))
```

Ein Slot je Instanz auf der CPU darf die Liste lesen ([[DRAW-59]]).

## Modell

```python
def slot_bodies(facts):
    """What stands behind the slots of draw and draw-strokes whose level is the GPU: a fn, or the name a let binds to one (GPU-05)."""
    return [value for node in calls_of(facts, lambda head: head in SLOTS) if call_parts(node) is not None
            for word, value in call_parts(node)[1].items() if SLOTS[built_in(node, facts)].get(word, 'cpu') != 'cpu']


GPU_BODIES.append(slot_bodies)
```
