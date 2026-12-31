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

Ruft ein Operator mit Typvariablen die Methode, zählt die Instanz für den Typ, mit dem der Kernel ihn nimmt:

```fuga clean value=_ size=2x1 unfinished=5
(defop hell [(f (Fn [Float] Float))] -> (Texture Float)
  (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.0) (f 1.0) 2.0))))
(definterface Matt [t] (matt [(x t)] -> Float))
(instance Matt Int (matt [n] 1.0))
(instance Matt Float (matt [x] _))
(defop fahl [(x t)] -> Float :where [(Matt t)] (matt x))
(hell fahl)
```

```fuga clean value=2x1[2.0;2.0] size=2x1 unfinished=5
(defop hell [(f (Fn [Int] Float))] -> (Texture Float)
  (generate (rel 1.0) (fn [p] (if (< p.uv.x 0.0) (f 1) 2.0))))
(definterface Matt [t] (matt [(x t)] -> Float))
(instance Matt Int (matt [n] 1.0))
(instance Matt Float (matt [x] _))
(defop fahl [(x t)] -> Float :where [(Matt t)] (matt x))
(hell fahl)
```

Und in einem Slot von `draw`:

```fuga clean value=_ size=2x1 unfinished=2
(let [h (fn [k] (draw (mesh [(vec2 0.0 0.0)]) :fragment (fn [f i] (k 1.0))))]
  (h (fn [x] _)))
```

Ein Slot, den die CPU rechnet, gehört nicht zum Kernel. Hier erreicht `:order` sein Loch nicht ([[HOLE-01]]):

```fuga clean value=2x1[2.0;2.0] size=2x1 unfinished=2
(draw (mesh [(vec2 -2.0 1.0) (vec2 6.0 1.0) (vec2 -2.0 -7.0)])
  :instances [1.0 2.0] :order (fn [i] (if (< i 5.0) i _)) :fragment (fn [f i] i))
```

Heißt im Kernel etwas anderes so wie eine Funktion mit einem Loch, die außerhalb steht, hat er seinen Wert:

```fuga clean value=gpu<1.0|1.0> unfinished=1
(let [f (fn [x] _)]
  (for-each [x (pool Float :capacity 2 :init (fn [i] 1.0))]
    (let [f (fn [y] y)] (f x))))
```

Steht das Loch außerhalb und fehlt damit nur ein Wert, gilt, was für jeden Wert gilt, der fehlt. `generate` bekommt eine Funktion und braucht alles, was sie von außen benutzt, auch in einem Zweig, den kein Texel nimmt ([[FAIL-02]]):

```fuga clean value=_ unfinished=1
(let [h _]
  (generate (pixels 1 1) (fn [p] (if (> p.uv.x 5.0) h 1.0))))
```

Ein `for-each` über einen Pool auf der GPU bekommt keine Funktion. Sein Körper braucht `h` erst, wo ein Element bis dorthin rechnet ([[INCR-04]]); dann hat das ganze `for-each` keinen Wert ([[EACH-37]]):

```fuga clean value=gpu<1.0|2.0> unfinished=1
(let [h _]
  (for-each [x (append (pool Float :capacity 2) [1.0 2.0])] (if (> x 5.0) h x)))
```

```fuga clean value=_ unfinished=1
(let [h _]
  (for-each [x (append (pool Float :capacity 2) [1.0 9.0])] (if (> x 5.0) h x)))
```

Eine Vorgabe mit einem Loch, die der Aufruf ersetzt, rechnet niemand:

```fuga clean value=2x1[1.25;1.75] size=2x1 unfinished=1
(defop plus [(x Float) :k (k Float :default _)] -> Float (+ x k))
(let [bild (fn [f] (generate (rel 1.0) (fn [p] (f p.uv.x))))]
  (bild (fn [x] (plus x :k 1.0))))
```

Und was der Delegate schon gerechnet einfängt, rechnete eine Funktion mit einem Loch auf der CPU, ohne es zu erreichen:

```fuga clean value=2x1[1.0;1.0] size=2x1 unfinished=2
(generate (rel 1.0)
  (let [h (fn [x] (if (< x 5.0) x _)) k (h 1.0)] (fn [p] k)))
```

In einem Operator mit Typvariablen zählt die Instanz, die sein Aufruf nimmt. Nehmen zwei Aufrufe verschiedene und hat nur eine ein Loch, hält das Modell an (Kasten `signatures` in [[59-interfaces]]):

```fuga clean value=2x1[2.0;2.0] size=2x1 unfinished=3
(definterface Mt [t] (mt [(x t)] -> Float))
(instance Mt Float (mt [x] x))
(instance Mt Int (mt [x] (if (< x 5) 1.0 _)))
(defop bild [(x t)] -> (Texture Float) :where [(Mt t)] (generate (rel 1.0) (fn [p] (mt x))))
(bild 2.0)
```

```fuga clean value=_ size=2x1 unfinished=3
(definterface Mt [t] (mt [(x t)] -> Float))
(instance Mt Float (mt [x] x))
(instance Mt Int (mt [x] (if (< x 5) 1.0 _)))
(defop bild [(x t)] -> (Texture Float) :where [(Mt t)] (generate (rel 1.0) (fn [p] (mt x))))
(bild 1)
```

```fuga clean open=signatures size=2x1 unfinished=3
(definterface Mt [t] (mt [(x t)] -> Float))
(instance Mt Float (mt [x] x))
(instance Mt Int (mt [x] (if (< x 5) 1.0 _)))
(defop bild [(x t)] -> (Texture Float) :where [(Mt t)] (generate (rel 1.0) (fn [p] (mt x))))
(let [a (bild 2.0)] (bild 1))
```

Steht daneben in einem anderen Slot ein Loch, das jeder Aufruf hat, ist es gleich, welche Instanz er nimmt:

```fuga clean value=_ size=2x1 unfinished=3,5
(definterface Mt [t] (mt [(x t)] -> Float))
(instance Mt Float (mt [x] x))
(instance Mt Int (mt [x] (if (< x 5) 1.0 _)))
(defop bild [(x t)] -> (Texture Float) :where [(Mt t)]
  (draw (mesh [(vec2 0.0 0.0)]) :vertex (fn [v i] _) :fragment (fn [f i] (mt x))))
(let [a (bild 2.0)] (bild 1))
```

Hat der Aufruf keinen Wert, hat auch nichts in ihm einen, und eine Zelle in einem Element behält, was sie hält ([[FAIL-07]]). Ein `for-each` mit einem Loch hat deshalb auch noch kein Element gerechnet: Ist das Loch nach dem ersten Tick gefüllt, beginnt `d` erst dann, und sein vorheriger Wert ist im zweiten Tick der Startwert:

```fuga clean value=_,gpu[0.0],gpu[1.0] unfinished=2
(sum (for-each [x (append (pool Float :capacity 1) [1.0])]
  (let [d (prev x 0.0)] (+ d _))))
;; === swap 1
(sum (for-each [x (append (pool Float :capacity 1) [1.0])]
  (let [d (prev x 0.0)] (+ d 0.0))))
```

Seine Sammlung steht außerhalb des Kernels und rechnet weiter:

```fuga clean value=_,_,gpu[3.0] unfinished=1
(sum (for-each [x (append (pool Float :capacity 1) [(let [n (+ (prev n 0.0) 1.0)] n)])] (+ x _)))
;; === swap 2
(sum (for-each [x (append (pool Float :capacity 1) [(let [n (+ (prev n 0.0) 1.0)] n)])] (+ x 0.0)))
```

Scheitert sie, scheitert der Aufruf daran, denn sie steht vor dem Loch ([[FAIL-19]]):

```fuga clean value="leer" unfinished=1
(match (catch (sum (for-each [x (append (pool Float :capacity 1) [(raise "leer")])] (+ x _))))
  ((Ok x) "ok")
  ((Err e) e.text))
```

Welche Funktion ein Muster aus einem Payload nimmt, verfolgt das Modell nicht. Ob in ihr ein Loch steht oder ob sie scheitern kann ([[GPU-18]]), weiß es dann nicht und hält an, wo ein GPU-Körper sie aufruft oder das Programm sie weitergibt (Kasten `fn-flow` in [[63-transitions]]):

```fuga clean open=fn-flow size=2x1 unfinished=1
(let [o (Some (fn [x] _))]
  (generate (rel 1.0) (fn [p] (match o ((Some f) (if (< p.uv.x 0.0) (f 1.0) 2.0)) ((None) 1.0)))))
```

```fuga clean open=fn-flow size=2x1
(let [o (Some (fn [x] (+ x 1.0)))
      bild (fn [f] (generate (rel 1.0) (fn [p] (f p.uv.x))))]
  (match o ((Some f) (bild f)) ((None) (bild (fn [x] x)))))
```

Ruft nur die CPU sie auf, hat das Programm seinen Wert:

```fuga clean value=2x1[2.0;2.0] size=2x1
(let [o (Some (fn [x] (+ x 1.0)))
      k (match o ((Some f) (f 1.0)) ((None) 0.0))]
  (generate (rel 1.0) (fn [p] k)))
```

## Modell

```python
KERNEL = 'kernel'         # the run's types name each call with a GPU body in which a hole stands, by its place


@functools.lru_cache(maxsize=32)
def unfinished_kernels(trees):
    """For the run: the calls with a GPU body, or one it reaches, in which a hole stands or a case is missing; such functions
    too, for one of them may come to a GPU body as a value; and of a body that is no fn which functions it reads from outside.
    Where only some of the calls of a generic defop lead to a hole, nobody knows which one it is."""
    facts = typing(facts_of(trees)).facts                # the typing notes the cases that are missing
    holes = [node.path for node in facts.notes.get('holes', [])] + list(facts.notes.get('missing-cases', {}))
    if not holes:
        return {}
    found = {}
    for place, bodies in computing(facts):
        types = {types_in(worth) for around, worth in bodies_computed(facts) if belongs_to(place, around)}      # which functions come, their values say
        met = {any(lies_in(hole, at) for at, worth, line in bodies_reached([(*body, None) for body in bodies(worth)], facts) for hole in holes)
               for worth in types - {frozenset()} or {frozenset()}}
        if True in met:
            found[KERNEL, place] = len(met) == 1 or found.get((KERNEL, place), False)      # of the slots of a draw one is enough
    t, elements = facts.notes['typing'], [node.path for hook in GPU_BODIES for node in hook(facts)]
    for u in facts.uses:
        for body in elements:
            if lies_in(u.path, body) and u.binding is not None and not lies_in(u.binding.place, body) and is_function(resolved(t.own.get(u.binding, ANY))):
                found.setdefault((CAPTURED, body[:-1]), []).append(u.name)
    return found


def computing(facts):
    """Each call with a GPU body and each function: its place, and a function that gives the bodies it computes where the
    names are worth that."""
    for node in [node for hook in GPU_BODIES for node in hook(facts)]:
        yield node.path[:-1], lambda worth: [body for f in functions_from(node.path, worth, facts) for body in bodies_of(f, facts)] or [(node.path, worth)]
    for call, head in facts.notes.get('calls', []):
        if lifts(call.path, facts):
            yield call.path, lambda worth: [body for f in functions_from(head.path, worth, facts) for body in bodies_of(f, facts, call)]
    for use in mixes(facts):
        yield use.path[:-1], lambda worth: [body for form in ways_led(use, worth, facts, True) for body in bodies_of((form.path, frozenset(), None), facts)]
    for form in functions(facts):
        yield form.path, lambda worth: bodies_of((form.path, worth, None), facts)


TYPED.append(unfinished_kernels)


@rule('GPU-20')
def functions_in_payloads(facts):
    """No finding: which function a pattern takes out of a payload the model does not follow, neither where a GPU body calls it
    nor where the program hands it on, perhaps to one (box fn-flow in chapter 63)."""
    bodies, t = gpu_bodies(facts), typing(facts)
    known, called = [form.path for form in functions(facts)], [head.path for call, head in facts.notes.get('calls', [])]
    for u in facts.uses if bodies else ():
        b = u.binding
        of_a_pattern = b is not None and not names_definition(b, facts) and not bound_by_let(b, facts) and b.place not in known
        if of_a_pattern and is_function(t.own.get(b, ANY)) and (u.path not in called or any(lies_in(u.path, place) for place, line in bodies)):
            leave_open(facts, 'fn-flow', f'welche Funktion {u.name} in Zeile {u.line} ist')
    return ()


def whole_kernel(call, run, *given):
    """A call with such a GPU body has no value, whatever its other arguments are; nor one that such a function comes to."""
    if unfinished_there(call, run) or any(unfinished(value, run) for value in given):
        raise Missing(HOLE)


def unfinished_there(node, run):
    """Does a hole stand in what this call or this function computes?"""
    met = run.types.get((KERNEL, written(node.path)))
    if met is False:
        not_modelled('signatures', f'welche Instanz der GPU-Körper in Zeile {node.line} nimmt')
    return met is not None


def unfinished(value, run):
    """Is this a function in which a hole stands, or in one that it reads where it stands?"""
    value = value.needed() if isinstance(value, Waiting) else value
    value = value.operator if isinstance(value, Bare) else value
    form = value.method if isinstance(value, Bound) else value.node if isinstance(value, (Function, Operator)) else None
    if form is None:                                     # no function, or one of the library
        return False
    place = written(form.path)
    return unfinished_there(form, run) or any(unfinished(read, run) for read in read_there(place, value.env, run))


def read_there(place, env, run):
    """The values of the names that what stands at this place reads from outside, but for the operators: what these compute
    says the text."""
    return [env.values[name] for name in run.types.get((CAPTURED, place), ()) if not isinstance(env.values.get(name), (Operator, type(None)))]


def as_one_kernel(original):
    def evaluate_kernel(node, env, run):
        hole = tried(whole_kernel, node, run, *read_there(written(node.path), env, run))
        if isinstance(hole, NoValue):                    # nothing in it computes; the collections stand outside
            all_of([tried(evaluate, c, env, run) for name, c in each_parts(node)[0]] + [hole])
        return original(node, env, run)
    return evaluate_kernel


FORMS['for-each'] = as_one_kernel(FORMS['for-each'])     # over a pool on the GPU
```
