---
type: rule
id: GPU-72
title: "Ein defop, dessen Ergebnis auf der GPU liegt"
status: decided
diagnostic: E-TYP-09
decisions:
  - "[[ADR-0111]]"
implementation: "`calls_on_top` hier; den Befund gibt `two_types` in [[GPU-70]]."
---
# GPU-72 Ein `defop`, dessen Ergebnis auf der GPU liegt

> Gibt der Körper eines `defop`, der nicht geliftet wird, auf oberster Ebene einen `(GpuValue T)`, wo sein Ergebnis `T` heißt, ist der Aufruf `E-TYP-09`, und die Meldung nennt den Weg.

Satz N3 zu derselben Karte ([[ADR-0111]]). Der Fehler steht am Aufruf, denn im GPU-Körper stimmt derselbe Operator ([[GPU-70]]):

```fuga finding=E-TYP-09@4 size=2x1
(defop rechts [(c (Texture Float)) (px IVec2)] -> Float
  (texel c (ivec2 (+ px.x 1) px.y) :edge :wrap))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (rechts a (ivec2 0 0)))
```

```pycon
>>> facts = gather(read("""(defop hell [(b (Texture Float))] -> Float (mean b :else 0.0))
... (hell (draw (mesh []) :size (vox 2 1 1) :fragment (fn [f i] 1.0)))"""))
>>> print(typing(facts).found['E-TYP-09', 2].text)
das Ergebnis von hell: erwartet Float, ist (GpuValue Float); auf oberster Ebene braucht es dort -> (GpuValue …), oder readback im Körper holt den Wert auf die CPU
```

Mit `-> (GpuValue Float)` passt er an beiden Stellen, und mit einem `readback` im Körper gibt er einen Wert der CPU:

```fuga clean value=gpu[0.75] size=2x1
(defop rechts [(c (Texture Float)) (px IVec2)] -> (GpuValue Float)
  (texel c (ivec2 (+ px.x 1) px.y) :edge :wrap))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (rechts a (ivec2 0 0)))
```

```fuga clean value=0.0,0.5 size=2x1 ticks=2
(defop hell [(b (Texture Float))] -> Float (readback (mean b :else 0.0) 0.0))
(hell (generate (rel 1.0) (fn [p] p.uv.x)))
```

Ein gelifteter Operator läuft je Texel, also im GPU-Körper ([[RASTER-30]]), und sein Aufruf gibt einen Wert auf der GPU:

```fuga clean value=gpu[0.25] size=2x1
(defop halb [(x Float)] -> Float (* x 0.5))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (halb (mean a :else 0.0)))
```

Auch wer den Operator über einen anderen Namen oder aus einem anderen Operator ruft, bekommt den Fehler. Der bloße Name ruft nicht, und steht der Aufruf im Körper eines Operators, den nur ein GPU-Körper ruft, gibt es ebenso keinen:

```fuga finding=E-TYP-09@4 size=2x1
(defop hell [(b (Texture Float))] -> Float (mean b :else 0.0))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))
      h hell]
  (h a))
```

```fuga finding=E-TYP-09@2 size=2x1
(defop hell [(b (Texture Float))] -> Float (mean b :else 0.0))
(defop doppelt [(b (Texture Float))] -> Float (* 2.0 (hell b)))
(doppelt (generate (rel 1.0) (fn [p] p.uv.x)))
```

```fuga clean value=1
(defop hell [(b (Texture Float))] -> Float (mean b :else 0.0))
(let [h hell] 1)
```

```fuga clean value=2x1[1.0;1.0] size=2x1
(defop hell [(b (Texture Float))] -> Float (mean b :else 0.0))
(defop doppelt [(b (Texture Float))] -> Float (* 2.0 (hell b)))
(let [a (generate (rel 1.0) (fn [p] p.uv.x))]
  (generate (rel 1.0) (fn [p] (doppelt a))))
```

## Modell

```python
def defop_of_result(node, facts):
    """The defop whose result this expression is, the last of its body, or None."""
    return next((defop for defop, b in facts.notes.get('defops', []) if defop.items[-1].path == node.path), None)


def calls_on_top(defop, facts):
    """The places on the top level where the defop is called, not lifted, or named as a value."""
    owner = next(b for node, b in functions(facts) if node is defop)
    return [call for call in used(owner, facts) if not lifts(call, facts) and on_top(call, facts)]
```
