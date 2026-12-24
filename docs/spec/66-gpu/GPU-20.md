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
    kernels += [(call.path, defop.path) for call, defop in operator_calls(facts) if lifts(call, facts)]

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
