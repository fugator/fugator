---
type: rule
id: GPU-24
title: "Was nicht lesbar ist, ist auch eingefangen ein Fehler"
status: decided
source: "NF Schritt 1 Nr. 8"
decisions:
  - "[[ADR-0058]]"
implementation: "list_on_the_gpu in [[GPU-41]] für Listen, captured_curve hier für Kurven; functions_from in [[66-gpu]] folgt einem fn, dessen Namen ein let bindet oder ein Aufruf übergibt."
---
# GPU-24 Was nicht lesbar ist, ist auch eingefangen ein Fehler

> Was in einem GPU-Körper nicht lesbar ist (Listen, Geometrie; `kern.md` 9.2), ist auch eingefangen ein Fehler.

Der Satz aus NF Schritt 1, wörtlich ([[ADR-0058]], Z1.66). `quellen` steht nur im `fn`, und der `fn` fängt es ein; im GPU-Körper aufgerufen ist es `E-GPU-04` am Aufruf. `quellen` ist eine Liste, deren Länge der Text nicht zeigt ([[GPU-42]]):

```fuga finding=E-GPU-04@3 size=2x1
(let [quellen (filter [0.5 0.25 1.0] (fn [x] (< 0.0 x)))
      f (fn [x] (fold x quellen (fn [s q] (+ s q))))]
  (generate (rel 1.0) (fn [p] (f p.uv.x))))
```

Auf der CPU aufgerufen geht es:

```fuga clean value=2.0
(let [quellen (filter [0.5 0.25 1.0] (fn [x] (< 0.0 x)))
      f (fn [x] (fold x quellen (fn [s q] (+ s q))))]
  (f 0.25))
```

Eine Kurve ist Geometrie (kern 6.4 Nr. 1, [[DRAW-01]]), und Geometrie liest ein GPU-Körper nicht ([[GPU-39]]). Fängt der Delegate eine Kurve ein, ist es darum `E-GPU-03`, auch wenn er sie nur weitergibt:

```fuga finding=E-GPU-03@2 size=2x1
(let [k (curve [(vec2 1.0 2.0)])]
  (generate (rel 1.0) (fn [p] (let [j k] p.uv.x))))
```

Auf der CPU weitergegeben geht es:

```fuga clean value=1
(let [k (curve [(vec2 1.0 2.0)])
      j k]
  1)
```

Ein Mesh ist Geometrie wie eine Kurve ([[DRAW-16]], [[ADR-0094]]); fängt der Slot `:fragment` von `draw` es ein, ist es ebenso `E-GPU-03`:

```fuga finding=E-GPU-03@2 size=2x2
(let [m (mesh [(vec2 -1.0 1.0) (vec2 1.0 1.0) (vec2 -1.0 -1.0)])]
  (draw m :fragment (fn [f i] (let [g m] (rgb 1.0 1.0 1.0)))))
```

Reicht der Delegate eine Kurve an einen Operator, fängt er sie ein; der Parameter des Operators fängt nichts ein, und der Fehler steht einmal da:

```fuga finding=E-GPU-03@4 size=2x1
(defop halb [(c (Curve Vec2)) (x Float)] -> Float (let [d c] (* 0.5 x)))
(let [k (curve [(vec2 1.0 2.0)])]
  (generate (rel 1.0) (fn [p] (halb
    k p.uv.x))))
```

Der Parameter eines Operators, in dem der GPU-Körper steht, ist dagegen eingefangen:

```fuga finding=E-GPU-03@2 size=2x1
(defop zeig [(c (Curve Vec2))] -> (Texture Float)
  (generate (rel 1.0) (fn [p] (let [d c] p.uv.x))))
(zeig (curve [(vec2 1.0 2.0)]))
```

Auch neben einem GPU-Körper, der sie nicht einfängt:

```fuga clean value=2x1[0.25;0.75] size=2x1
(let [k (curve [(vec2 1.0 2.0)])
      j k]
  (generate (rel 1.0) (fn [p] p.uv.x)))
```

## Modell

```python
@rule('GPU-24')
def captured_curve(facts):
    """A name bound outside a GPU body that holds a curve, a mesh or a text that is set, used in it (DRAW-01, DRAW-16, LETTER-08); a field path GPU-28 reports."""
    t = typing(facts)
    lines = set()
    for use in facts.uses:
        typ = seen(t.types.get(use.path, ANY), t)
        if use.binding is not None and not is_field_path(node_at(facts, use.path)) and isinstance(typ, Con) and typ.name in ('Curve', 'Mesh', 'Layout'):
            lines |= {use.line if line is None else line for place, line in gpu_bodies(facts)
                      if lies_in(use.path, place) and not belongs_to(use.binding.place, place)}
    for line in sorted(lines):
        yield Finding('E-GPU-03', line, 'Geometrie im GPU-Körper, auch eingefangen; der Ausweg sind die Slots von draw')
```
