---
type: rule
id: GPU-79
title: "Ein Wert auf der GPU im GPU-Körper"
status: decided
decisions:
  - "[[ADR-0111]]"
---
# GPU-79 Ein Wert auf der GPU im GPU-Körper

> In einem GPU-Körper sind `T` und `(GpuValue T)` derselbe Typ, auf oberster Ebene sind es zwei.

Satz N1, die Antwort „A: Einfach Stoffe“ auf Karte K1 ([[ADR-0111]]). Im GPU-Körper liegt alles auf der GPU ([[GPU-01]]), darum muss der Typ den Ort dort nicht nennen. So rechnet SZ-09 die Nachbarn eines Texels, hier im Kleinen mit einem `Float`:

```fuga clean value=2x1[0.75;0.25] size=2x1
(defop rechts [(c (Texture Float)) (px IVec2)] -> Float
  (texel c (ivec2 (+ px.x 1) px.y) :edge :wrap))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (generate (rel 1.0) (fn [p] (rechts a p.px))))
```

Ein Operator, der den Ort nennt, passt dort ebenso:

```fuga clean value=2x1[0.75;0.25] size=2x1
(defop rechts [(c (Texture Float)) (px IVec2)] -> (GpuValue Float)
  (texel c (ivec2 (+ px.x 1) px.y) :edge :wrap))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (generate (rel 1.0) (fn [p] (rechts a p.px))))
```

Dasselbe gilt für jeden anderen Wert auf der GPU, etwa ein Aggregat, und wo zwei Werte denselben Typ haben müssen:

```fuga clean value=2x1[0.75;0.0] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      m (mean a :else 0.0)]
  (generate (rel 1.0) (fn [p] (let [q (texel a p.px)] (if (< q m) (+ q m) 0.0)))))
```

Das gilt auch für einen Namen, dessen Typ erst ein Gebrauch im GPU-Körper festlegt; ein Raster bleibt dort ein Raster:

```fuga clean value=2x1[1.25;1.75] size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      h (fn [b w] (generate (rel 1.0) (fn [p] (+ (if w b b) (texel a p.px)))))]
  (h 1.0 true))
```

```fuga clean value=2x1[1.0;1.0] size=2x1
(defop hell [(b (Texture Float))] -> (GpuValue Float) (mean b :else 0.0))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      h (fn [b] (generate (rel 1.0) (fn [p] (+ (hell b) (hell b)))))]
  (h a))
```

Auf oberster Ebene sind es zwei Typen, und ein Wert auf der GPU steht nicht neben einem der CPU:

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  [(mean a :else 0.0) 1.0])
```

```fuga finding=E-TYP-09@2 size=2x1
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (if true (mean a :else 0.0) 1.0))
```

```fuga finding=E-TYP-05@2 size=2x1 ticks=2
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      s (+ (prev s 0.0) (mean a :else 0.0))]
  s)
```

## Modell

```python
def run_places(node, t):
    """Where what stands at this node computes: there, and a function where it is called or goes to (goes_to)."""
    if not shown_fn(final_type(node, t)):
        return [node.path]
    found, elsewhere = goes_to(node, t.facts)
    return [call for call, args in found] + elsewhere


def two_types(t):
    """Where a (GpuValue T) met a T on the top level, that is a finding of the place (sides in 54-types)."""
    for node, text, code in t.sides:
        given = defop_of_result(node, t.facts)
        if given is not None:
            for call in calls_on_top(given, t.facts):
                t.report('E-TYP-09', call.line, f'{text}; auf oberster Ebene braucht es dort -> (GpuValue …), oder readback im Körper holt den Wert auf die CPU')
        elif any(on_top(node_at(t.facts, place), t.facts) for place in run_places(node, t)):
            node, code = t.blamed(node, code) if code != 'E-TYP-10' else (node, code)
            t.report(code, node.line, f'{text}; ein Wert der GPU kommt nur über readback auf die CPU')


AT_LAST.append(two_types)
```
