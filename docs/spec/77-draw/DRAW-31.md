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
    """The slots of a call of draw or draw-strokes whose level is the GPU: the fn written there, or the one a let
    binds to the name written there (GPU-05)."""
    found = []
    for node in calls_of(facts, lambda head: head in SLOTS):
        parts = call_parts(node)
        for word, value in (parts[1].items() if parts is not None else ()):
            if SLOTS[built_in(node, facts)].get(word) in ('gpu', 'vertex', 'pixel'):
                e = bound_expression(value, facts) if is_name(value) else None
                found.append(((value if e is None else e).path, None, value.path))
    return found


GPU_BODIES.append(slot_bodies)
```
