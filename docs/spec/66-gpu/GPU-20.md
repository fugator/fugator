---
type: rule
id: GPU-20
title: "Eine Baustelle gilt für den ganzen Kernel"
status: decided
source: "NE 6.1a, F2"
decisions:
  - "[[ADR-0058]]"
---
# GPU-20 Eine Baustelle gilt für den ganzen Kernel

> Im GPU-Körper gilt eine Baustelle für den ganzen Aufruf des Kernels, weil dort nichts einzeln scheitern kann (5.2b, Folge 3).

Der Satz aus NE 6.1a, wörtlich ([[ADR-0058]], Z1.64). Das ganze Raster hat in diesem Tick keinen Wert, nicht nur die linke Hälfte:

```fuga clean value=_ size=2x1 unfinished=1
(generate (rel 1.0) (fn [p] (if (< p.uv.x 0.5) _ 1.0)))
```

Das gilt auch, wenn kein Texel das Loch erreicht, hier in keinem Tick; auf der CPU stört ein Loch in einem Zweig, der nicht läuft, nichts ([[HOLE-01]]):

```fuga clean value=_ size=2x1 unfinished=1
(generate (rel 1.0) (fn [p] (if (< p.uv.x 5.0) 1.0 _)))
```

```fuga clean value=1.0 unfinished=1
(let [x 0.25] (if (< x 5.0) 1.0 _))
```

Ebenso hinter einem Namen, in einem Operator, den der Körper ruft, in einem, der über ein Raster angehoben ist, und an einem Fall, der einem `match` fehlt:

```fuga clean value=_ size=2x1 unfinished=1
(let [f (fn [p] (if (< p.uv.x 5.0) 1.0 _))]
  (generate (rel 1.0) f))
```

```fuga clean value=_ size=2x1 unfinished=1
(defop f [(x Float)] -> Float (if (< x 5.0) 1.0 _))
(generate (rel 1.0) (fn [p] (f p.uv.x)))
```

```fuga clean value=_ size=2x1 unfinished=1
(defop f [(x Float)] -> Float (if (< x 5.0) 1.0 _))
(f (generate (rel 1.0) (fn [p] p.uv.x)))
```

Ebenso in einer Methode, die über ein Raster angehoben ist, und in einer Instanz von `Lerp`, mit der die Bibliothek je Texel mischt ([[FADE-52]]):

```fuga clean value=_ size=2x1 unfinished=2
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] (if (< x 5.0) 1.0 _)))
(hell (generate (rel 1.0) (fn [p] p.uv.x)))
```

```fuga clean value=_ size=2x1 unfinished=2
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (if (< w 5.0) a _)))
(let [s (lerp (fill (rel 1.0) (Stufe :n 0.0)) (fill (rel 1.0) (Stufe :n 1.0)) 0.5)]
  s.n)
```

Auf der CPU rechnet dieselbe Instanz bis an das Loch, und eine Instanz ohne Loch hat ihren Wert, auch neben einer mit Loch:

```fuga clean value=1.0 unfinished=2
(defrecord Stufe (n Float))
(instance Lerp Stufe (lerp [a b w] (if (< w 5.0) a _)))
(let [s (lerp (Stufe :n 1.0) (Stufe :n 2.0) 0.5)]
  s.n)
```

```fuga clean value=2x1[1.0;1.0] size=2x1 unfinished=2
(definterface Hell [t] (hell [(x t)] -> Float))
(instance Hell Float (hell [x] (if (< x 5.0) 1.0 _)))
(instance Hell Int (hell [n] 1.0))
(generate (rel 1.0) (fn [p] (hell 3)))
```

Und an einem Fall, der einem `match` fehlt:

```fuga clean value=_ size=2x1 unfinished=2
(let [o (Some 1.0)]
  (generate (rel 1.0) (fn [p] (match o ((Some x) x)))))
```

Ein `draw` mit einem Loch in einem Slot der GPU hat ebenso keinen Wert, und ein `for-each` über einen Pool auf der GPU:

```fuga clean value=_ size=2x1 unfinished=2
(draw (mesh [(vec2 0.0 0.0)])
  :fragment (fn [f i] _))
```

```fuga clean value=_ unfinished=2
(let [xs (pool Int :capacity 2 :init (fn [i] i))]
  (for-each [x xs] (if (< x 5) x _)))
```

## Modell

```python
KERNEL = 'kernel'         # the run's types name each call with a GPU body in which a hole stands, by its place


@functools.lru_cache(maxsize=32)
def unfinished_kernels(trees):
    """For the run: the calls with a GPU body, or one it reaches, in which a hole stands or a case is missing."""
    facts = typing(facts_of(trees)).facts                # the typing notes the cases that are missing
    holes = [node.path for node in facts.notes.get('holes', [])] + list(facts.notes.get('missing-cases', {}))
    behind = [(node, behind_names(node, facts)) for hook in GPU_BODIES for node in hook(facts)]
    kernels = [(node.path[:-1], fn.path) for node, fn in behind]
    kernels += [(call.path, form.path) for call, head in facts.notes.get('calls', []) if lifts(call.path, facts) for form in one_way(head, facts)]
    kernels += [(use.path[:-1], form.path) for use in mixes(facts) for form in one_way(use, facts, True)]

    def reached(place):
        found = [place]
        for at in found:                                 # it grows while it is read
            found += [body for body, line in called_from(at, facts) if body not in found]
        return found
    return {(KERNEL, call): True for call, body in kernels if any(lies_in(hole, at) for at in reached(body) for hole in holes)}


TYPED.append(unfinished_kernels)


def whole_kernel(call, run):
    """A call with such a GPU body has no value, whatever its other arguments are."""
    if run.types.get((KERNEL, written(call.path))):
        raise Missing(HOLE)


def as_one_kernel(original):
    def evaluate_kernel(node, env, run):
        value = original(node, env, run)
        whole_kernel(node, run)
        return value
    return evaluate_kernel


FORMS['for-each'] = as_one_kernel(FORMS['for-each'])     # over a pool on the GPU
```
