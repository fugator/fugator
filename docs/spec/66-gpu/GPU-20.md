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

Das Loch kann auch in einer Funktion stehen, die erst ein Aufruf hineingibt. Hier ruft sie kein Element auf, und die Rechnung hat trotzdem keinen Wert:

```fuga clean value=_ unfinished=3
(defop hell [(f (Fn [Float] Float))] -> (GpuValue Float)
  (sum (for-each [e (append (pool Float :capacity 2) [1.0])] (if (< e 0.0) (f e) 1.0))))
(hell (fn [x] _))
```

Eine Funktion mit einem Loch, die nur daneben steht, nimmt der Rechnung den Wert nicht:

```fuga clean value=gpu<2.0|2.0> unfinished=1
(let [h (fn [x] (if (< x 0.0) _ x))
      xs (for-each [x (pool Float :capacity 2 :init (fn [i] 1.0))] (* x 2.0))
      k (h 1.0)]
  xs)
```

Mit einer anderen Funktion rechnet derselbe Operator:

```fuga clean value=2x1[2.0;2.0] size=2x1 unfinished=4
(defop hell [(f (Fn [Float] Float))] -> (Texture Float)
  (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.0) (f 1.0) 2.0))))
(let [a (hell (fn [x] x))
      b (hell (fn [x] _))]
  a)
```

```fuga clean value=_ size=2x1 unfinished=4
(defop hell [(f (Fn [Float] Float))] -> (Texture Float)
  (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.0) (f 1.0) 2.0))))
(let [a (hell (fn [x] x))
      b (hell (fn [x] _))]
  b)
```

Ebenso, wo eine Funktion sie nur aufruft, und am bloßen Namen eines Operators oder einer Methode ([[FN-05]]):

```fuga clean value=_ size=2x1 unfinished=4
(let [h (fn [f]
          (let [d (fn [p] (if (< p.uv.x 0.0) (f p) 1.0))]
            (generate (rel 1.0) d)))]
  (h (fn [p] _)))
```

```fuga clean value=_ size=2x1 unfinished=3
(defop hell [(f (Fn [Float] Float))] -> (Texture Float)
  (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.0) (f 1.0) 2.0))))
(defop matt [(x Float)] -> Float _)
(hell matt)
```

```fuga clean value=_ size=2x1 unfinished=4
(defop hell [(f (Fn [Float] Float))] -> (Texture Float)
  (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.0) (f 1.0) 2.0))))
(definterface Matt [t] (matt [(x t)] -> Float))
(instance Matt Float (matt [x] _))
(hell matt)
```

Und in einem Slot von `draw`:

```fuga clean value=_ size=2x1 unfinished=2
(let [h (fn [k] (draw (mesh [(vec2 0.0 0.0)]) :fragment (fn [f i] (k 1.0))))]
  (h (fn [x] _)))
```

## Modell

```python
KERNEL = 'kernel'         # the run's types name each call with a GPU body in which a hole stands, by its place


@functools.lru_cache(maxsize=32)
def unfinished_kernels(trees):
    """For the run: the calls with a GPU body, or one it reaches, in which a hole stands or a case is missing; such functions
    too, for one of them may come to a GPU body as a value; and of a body that is no fn which functions it reads from outside."""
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
    forms = [form for form, _ in (*facts.notes.get('fns', []), *facts.notes.get('defops', []))]
    forms += [m for node in facts.notes.get('instance-forms', []) for m in node.items[3:]]
    t, reads = facts.notes['typing'], {}
    for u in facts.uses:
        for call, body in kernels:
            if lies_in(body, call) and lies_in(u.path, body) and is_function(resolved(t.own.get(u.binding, ANY))):
                reads.setdefault((CAPTURED, call), []).append(u.name)
    return {(KERNEL, call): True for call, body in [*kernels, *((form.path, form.path) for form in forms)] if any(lies_in(hole, at) for at in reached(body) for hole in holes)} | reads


TYPED.append(unfinished_kernels)


def whole_kernel(call, run, *given):
    """A call with such a GPU body has no value, whatever its other arguments are; nor one that such a function comes to."""
    if run.types.get((KERNEL, written(call.path))) or any(unfinished(value, run) for value in given):
        raise Missing(HOLE)


def unfinished(value, run):
    """Is this a function in which a hole stands, or in one that it reads where it stands?"""
    value = value.needed() if isinstance(value, Waiting) else value
    value = value.operator if isinstance(value, Bare) else value
    form = value.method if isinstance(value, Bound) else value.node if isinstance(value, (Function, Operator)) else None
    if form is None:                                     # no function, or one of the library
        return False
    place = written(form.path)
    return (KERNEL, place) in run.types or any(unfinished(read, run) for read in read_there(place, value.env, run))


def read_there(place, env, run):
    """The values of the names that what stands at this place reads from outside."""
    return [env.values[name] for name in run.types.get((CAPTURED, place), ()) if name in env.values]


def as_one_kernel(original):
    def evaluate_kernel(node, env, run):
        value = original(node, env, run)
        whole_kernel(node, run, *read_there(written(node.path), env, run))
        return value
    return evaluate_kernel


FORMS['for-each'] = as_one_kernel(FORMS['for-each'])     # over a pool on the GPU
```
