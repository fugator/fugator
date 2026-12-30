---
type: rule
id: INCR-15
title: "Was klein ist"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 15"
---
# INCR-15 Was klein ist

> Klein ist auf der CPU eine Rechnung auf Zahlen, Vektoren, Farben, Enums und Records daraus, ohne Schleife, ohne Rekursion und ohne nativen Code, der sich nicht als klein ausweist; auf der GPU feste Arbeit je Texel oder je Element.

Der zweite Satz von kern 7 Nr. 15, wörtlich ([[ADR-0085]]). Ob ein Ausdruck klein ist, hängt an dem, was er selbst rechnet, nicht an seinen Teilen (P2): `(+ (fold 0 xs f) 1)` ist klein, der `fold` darin nicht. `let`, `if`, `match`, ein Name und ein `fn` rechnen nichts Eigenes; was sie weiterreichen, steht dort, wo es gerechnet wird.

```fuga clean value=4,4,4,4
(let [xs [1 2]]
  (+ (fold 0 xs (fn [a x] (+ a x))) 1))
```

```pycon
>>> report('(let [xs [1 2]] (+ (fold 0 xs (fn [a x] (+ a x))) 1))')
L S S S  [1 2]
L S S S  (fold 0 xs (fn [a x] (+ a x)))
```

Auf der GPU ist feste Arbeit je Texel klein, auch wenn sie ein ganzes Raster füllt (F2, Antwort A): `generate` mit einem Delegate fester Arbeit und was geliftet wird ([[67-rasters]]).

```pycon
>>> report('(* (generate (rel 1.0) (fn [p] 0.5)) 2.0)', ticks=2, size=(2, 1))
```

Fest ist die Arbeit je Texel oder je Element auch in einem `iterate`, dessen Zahl von Schritten im Text steht, in einem `for-each` über einen Pool auf der GPU ohne Zustand im Körper (`nf-abschluss.md` Abschnitt 5, Punkt 4) und in einem `filter` über einen, denn er „leert Plätze und schiebt nicht zusammen“ ([[COLL-36]]), wenn in ihren Körpern nichts steht, das nicht klein ist. `append` an einen solchen Pool ist nicht klein: Welchen Platz ein Element bekommt, hängt an den anderen ([[COLL-22]]), und eine Sammlung der CPU geht als Upload auf die GPU ([[GPU-62]]). Von den vier Formen nach der Liste zeigt der Bericht deshalb nur `append` und `count`:

```pycon
>>> report("""(let [n (+ (prev n 0.0) 1.0)
...       ps (append (pool Float :capacity 4) [1.0 2.0])]
...   (count (filter (for-each [p ps] (* p n)) (fn [p] (< p 5.0)))))""")
L S S S  (append (pool Float :capacity 4) [1.0 2.0])
L S S S  (pool Float :capacity 4)
L S S S  [1.0 2.0]
L L L L  (count (filter (for-each [p ps] (* p n)) (fn [p] (< p 5.0))))
```

Liegt derselbe Pool auf der CPU, ist keine davon klein ([[INCR-17]]):

```pycon
>>> report("""(let [n (+ (prev n 0.0) 1.0)
...       ps (append (pool Float :capacity 4 :domain :cpu) [1.0 2.0])]
...   (count (filter (for-each [p ps] (* p n)) (fn [p] (< p 5.0)))))""")
L S S S  (append (pool Float :capacity 4 :domain :cpu) [1.0 2.0])
L S S S  (pool Float :capacity 4 :domain :cpu)
L S S S  [1.0 2.0]
L L L L  (count (filter (for-each [p ps] (* p n)) (fn [p] (< p 5.0))))
L L L L  (filter (for-each [p ps] (* p n)) (fn [p] (< p 5.0)))
L L L L  (for-each [p ps] (* p n))
```

Zeigt der Text nicht, dass die Sammlung ein Pool auf der GPU ist, sagt es ihr Typ, hier am Wert eines `do`. Liegt der Pool auf der GPU, bleibt der `for-each` klein und bekommt keinen Hinweis ([[INCR-28]]), auf der CPU schon:

```fuga clean
(let [ps (pool Float :capacity 2 :init (fn [i] 1.5))]
  (for-each [p (do ps)] (* p (seconds now))))
```

```fuga finding=W-KOSTEN-02@2
(let [ps (pool Float :capacity 2 :domain :cpu)]
  (for-each [p (do ps)] (* p (seconds now))))
```

Steht im Delegate etwas, das nicht klein ist, ist auch der `filter` nicht klein, hier wegen der Liste `[p]`; ebenso, wo ein Name den Delegate nennt:

```fuga finding=W-KOSTEN-02@2
(let [ps (pool Float :capacity 2 :init (fn [i] 1.5))]
  (filter ps (fn [p] (< (sum [p]) (seconds now)))))
```

```fuga finding=W-KOSTEN-02@3
(let [ps (pool Float :capacity 2 :init (fn [i] 1.5))
      f (fn [p] (< (sum [p]) (seconds now)))]
  (filter ps f))
```

```fuga clean
(let [ps (pool Float :capacity 2 :init (fn [i] 1.5))
      f (fn [p] (< p (seconds now)))]
  (filter ps f))
```

Ein `for-each`, der nicht so geschrieben ist, wie ihn [[48-for-each]] verlangt, bekommt nur diesen Befund, keinen über seine Kosten:

```fuga finding=E-FORM-03@1
(for-each [x [5 6] (new-id x)] x)
```

Ein Loch macht nichts teuer: Was seinen Wert daraus bekommt, rechnet nie ([[FAIL-03]]):

```fuga clean value=_ unfinished=1
(for-each [x _] (* x (seconds now)))
```

Steht statt des Delegates etwas, das keine Funktion ist, sagt das nur [[TYPE-04]]:

```fuga finding=E-TYP-09@2
(let [ps (pool Float :capacity 2 :init (fn [i] 1.5))]
  (filter ps (seconds now)))
```

Fest ist die Arbeit auch im Körper einer Methode, die der GPU-Körper aufruft:

```fuga clean size=2x1 value=2x1[0.03125;0.09375]
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell Float (hell [x] (iterate x 3 (fn [y i] (* y 0.5)))))
(generate (rel 1.0) (fn [p] (+ (* 0.0 (seconds now)) (hell p.uv.x))))
```

Und auch, wenn derselbe Operator daneben auf der CPU eine Zahl rechnet, die steht:

```fuga clean size=2x1 value=2x1[0.15625;0.21875]
(defop kette [(x Float)] -> Float (iterate x 3 (fn [y i] (* y 0.5))))
(let [a (kette 1.0)]
  (generate (rel 1.0) (fn [p] (+ (* 0.0 (seconds now)) (+ a (kette p.uv.x))))))
```

Auf der CPU ist dieselbe Schleife nicht klein, und was sich mit der Zeit bewegt, bekommt den Hinweis:

```fuga finding=W-KOSTEN-02@3 open=rates
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell Float (hell [x] (iterate x 3 (fn [y i] (* y 0.5)))))
(+ (hell 1.0) (hell (seconds now)))
```

Ein Loch, in das dieselbe Methode passt, ändert daran nichts:

```fuga finding=W-KOSTEN-02@3 open=rates unfinished=3
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell Float (hell [x] (iterate x 3 (fn [y i] (* y 0.5)))))
(+ (hell _) (hell (seconds now)))
```

Rechnet ein Operator auf beiden Seiten, ist die Schleife in ihm nur auf der GPU klein. Bewegt sich, was er auf der CPU rechnet, stehen die Hinweise dort, an der Schleife und am Aufruf:

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@3 size=2x1 value=2x1[0.96875;2.65625]
(defop kette [(x Float) (t Float)] -> Float
  (iterate x 3 (fn [y i] (* y (+ t 0.5)))))
(let [a (kette 1.0 (seconds now))]
  (generate (rel 1.0) (fn [p] (+ a (kette p.uv.x 1.0)))))
```

```fuga finding=W-KOSTEN-02@2,W-KOSTEN-02@4 value=gpu<0.3125|0.3125>
(defop kette [(x Float) (t Float)] -> Float
  (iterate x 3 (fn [y i] (* y (+ t 0.5)))))
(let [ps (pool Float :capacity 2 :init (fn [i] 1.5))
      a (kette 1.0 (seconds now))]
  (for-each [q ps] (+ a (kette q (seconds now)))))
```

Ebenso ein `fn` und was die Bibliothek mit einer Instanz mischt:

```fuga finding=W-KOSTEN-02@1 size=2x1 value=2x1[0.15625;0.21875]
(let [f (fn [x] (iterate x 3 (fn [y i] (* y (+ (seconds now) 0.5)))))
      a (f 1.0)]
  (generate (rel 1.0) (fn [p] (+ a (f p.uv.x)))))
```

```fuga finding=W-KOSTEN-02@3 open=rates size=2x1 value=2x1[0.0]
(defrecord W (x Float))
(instance Lerp W (lerp [a b t] (W :x (iterate a.x 3 (fn [y i] (* y 0.5))))))
(let [w (lerp (W :x 1.0) (W :x 2.0) (seconds now))]
  (generate (rel 1.0) (fn [p] (+ w.x (let [u (lerp (W :x p.uv.x) (W :x 2.0) 0.5)] u.x)))))
```

Gibt ein Name den Delegate, rechnet auch, was er nennt, auf der GPU:

```fuga clean size=2x1 value=2x1[0.0;0.0]
(let [kette (fn [p] (iterate p.uv.x 3 (fn [y i] (* y (seconds now)))))]
  (generate (rel 1.0) kette))
```

Dasselbe sagt der Bericht: Von einem Operator, einem `fn` und einer Instanz, die auf beiden Seiten rechnen, steht nur, was auf der CPU rechnet:

```pycon
>>> report('''(defop kette [(x Float)] -> Float (iterate x 3 (fn [y i] (* y 0.5))))
... (let [ps (pool Float :capacity 2 :init (fn [i] 1.5)) a (kette 1.0)]
...   (for-each [q ps] (+ a (kette q))))''', ticks=2)
L S  (iterate x 3 (fn [y i] (* y 0.5)))  (im Aufruf (kette 1.0))
L S  (pool Float :capacity 2 :init (fn [i] 1.5))
L S  (kette 1.0)
>>> report('''(let [f (fn [x] (iterate x 3 (fn [y i] (* y 0.5)))) ps (pool Float :capacity 2 :init (fn [i] 1.5)) a (f 1.0)]
...   (for-each [q ps] (+ a (f q))))''', ticks=2)
L S  (iterate x 3 (fn [y i] (* y 0.5)))  (im Aufruf (f 1.0))
L S  (pool Float :capacity 2 :init (fn [i] 1.5))
>>> report('''(defrecord W (x Float))
... (instance Lerp W (lerp [a b t] (W :x (iterate a.x 3 (fn [y i] (* y 0.5))))))
... (let [ps (pool Float :capacity 2 :init (fn [i] 1.5)) w (lerp (W :x 1.0) (W :x 2.0) 0.5)]
...   (for-each [q ps] (+ w.x (let [u (lerp (W :x q) (W :x 2.0) 0.5)] u.x))))''', ticks=2)
L S  (iterate a.x 3 (fn [y i] (* y 0.5)))  (im Aufruf (lerp (W :x 1.0) (W :x 2.0) 0.5))
L S  (pool Float :capacity 2 :init (fn [i] 1.5))
L S  (lerp (W :x 1.0) (W :x 2.0) 0.5)
```

Eine Schleife in einem GPU-Körper, die Schritte zählt oder über eine Liste läuft, ist ebenso feste Arbeit, auch wenn der Text nur ihre Obergrenze nennt ([[INCR-43]]). Steht in einem GPU-Körper anderes, das sonst nicht klein ist, weiß das Modell nicht, ob seine Arbeit fest ist, und hält am Kasten `gpu-work` in [[71-incremental]] an.

Ein Aufruf eines rekursiven Operators ist nicht klein ([[INCR-07]]); nativer Code nur mit `:small` ([[NATIVE-30]]), `delay` also nicht ([[89-native]]). Ob eine Rechnung auf `Bool` klein ist, sagt [[INCR-34]].

## Modell

```python
def fixed_work(node, facts, gpu, seen=()):
    """Is the work of this form fixed per texel or per element on the GPU, and so small? The delegate of a generate,
    the body of a for-each over a pool there, without state, the delegate of a filter over one, and in a GPU body any form
    that counts steps or runs over lists (INCR-43), where all they compute is small. gpu: does it compute in a GPU body?"""
    head, t = node.items[0].text, typing(facts)
    faulty = [u.path for u in facts.uses if u.binding is not None and like_a_hole(u, t)]      # E-KAUSAL-01 and others say so
    over = [c for name, c in each_parts(node)[0]] if head == 'for-each' else []
    if any(a.path in t.types and final_type(a, t) == ANY and a.path not in faulty for a in (*node.items, *over)):
        return True                                       # what gets its value from a hole never runs (FAIL-03)
    if head == 'generate' and len(node.items) > 2 or head == 'filter' and len(node.items) > 2 and over_gpu_pool(node, facts):
        gpu = gpu or head == 'generate'
        computed = delegate_body(node.items[2], facts, gpu)
    elif head == 'for-each' and over_gpu_pool(node, facts) and not has_state(node, facts):
        computed = each_parts(node)[2]
    elif gpu and loops(node, facts):
        computed = (each_parts(node)[2] if head == 'for-each' else
                    [e for a in node.items if is_function(final_type(a, t)) for e in delegate_body(a, facts, gpu)])
    elif gpu or head == 'for-each' and over_gpu_pool(node, facts):
        not_modelled('gpu-work', f'ob {text_of(node)} in Zeile {node.line} feste Arbeit auf der GPU ist')
    else:
        return False
    return not any(computes_not_small(computing(e), facts, gpu, seen) for e in computed)


def over_gpu_pool(call, facts):
    """Does this for-each or filter run over a pool on the GPU?"""
    collection = each_parts(call)[0][0][1] if call.items[0].text == 'for-each' else call.items[1]
    return (collection_kind(collection, facts) or kind_by_type(collection, call, facts)) == 'gpu-pool'


def delegate_body(delegate, facts, gpu):
    """What a delegate computes: the body of the fn written there, or of the functions its name or another expression gives (INCR-20, FN-29)."""
    if is_call(delegate) and delegate.items[0].text == 'fn' and fn_parts(delegate) is not None:
        return fn_parts(delegate)[1]
    use = next((u for u in facts.uses if u.path == delegate.path and u.binding is not None), None)
    if use is not None:
        return body_called(use, facts, gpu, ())
    if not is_function(final_type(delegate, typing(facts))):
        return []                                         # one of the library, or a fault that others name
    return ([node_at(facts.top, place) for function in functions_from(delegate.path, frozenset(), facts) for place, worth in bodies_of(function, facts)]
            or not_modelled('small-instances', f'welche Funktion {text_of(delegate)} in Zeile {delegate.line} gibt'))
```
