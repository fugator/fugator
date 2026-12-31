---
type: rule
id: INCR-43
title: "Eine Schleife im GPU-Körper ist feste Arbeit"
status: proposed
decisions:
  - "[[ADR-0199]]"
implementation: "`loops` und `computes_on` hier, gefragt in [[INCR-15]] und [[INCR-28]]"
---
# INCR-43 Eine Schleife im GPU-Körper ist feste Arbeit

> Eine Schleife in einem GPU-Körper, deren Grenze beim Übersetzen feststeht, ist feste Arbeit, wenn sie nur Kleines rechnet.

Die Antwort auf die Karte vom 29.12.2026 ([[ADR-0199]], [[NR-255]]). Feste Arbeit ist auf der GPU klein ([[INCR-15]]). Schleife heißt hier, was Schritte zählt oder über eine Liste läuft. Welche Grenze sie in einem GPU-Körper braucht, sagt [[GPU-43]]: eine Zahl im Text, als Schrittzahl, hinter `:max` oder an `bounded`. Eine Liste, deren Länge der Text zeigt, hat ihre Grenze an dieser Länge ([[GPU-42]]). Ohne Grenze ist die Schleife ein Fehler, also ist in einem Programm ohne Fehler jede Schleife in einem GPU-Körper feste Arbeit, wenn sie nur Kleines rechnet.

Ein Aggregat über einen Pool oder ein Raster ist hier nicht gemeint, obwohl auch ihre Größe feststeht: Davon handelte die Karte nicht, und das Modell hält dort an (Kasten `gpu-work` in [[71-incremental]]).

Ein Bild, das sich mit der Zeit bewegt, bekommt darum keinen Hinweis zu den Kosten ([[INCR-28]]), auch wenn es über eine Liste läuft, deren Länge wechselt. So schreibt man Ringe, Tropfen oder Funken:

```fuga clean value=2x1[7.5;22.5] size=2x1
(defop summe [(punkte (List Float)) (t Float)] -> (Texture Float)
  (generate (rel 1.0) (fn [p]
    (fold 0.0 (bounded punkte 8) (fn [s x] (+ s (* x (+ t p.uv.x))))))))
(summe (filter [10.0 0.0 20.0] (fn [x] (< 0.0 x))) (seconds now))
```

Ebenso hinter `:max`, wo erst der Lauf sagt, wie viele Schritte es werden. Im Korpus folgt `05-raymarch` so je Texel einem Strahl, mit höchstens 96 Schritten:

```fuga clean value=2x1[0.125;0.375] size=2x1
(let [n (+ 1 (round-int (seconds now)))]
  (generate (rel 1.0) (fn [p] (iterate p.uv.x n (fn [x i] (* x 0.5)) :max 8))))
```

```fuga clean value=2x1[1.0;1.5] size=2x1
(generate (rel 1.0) (fn [p]
  (+ (seconds now) (iterate-until p.uv.x (fn [x i] (* x 2.0)) (fn [x] (not (< x 1.0))) :max 8))))
```

Erst recht, wo der Text die Zahl selbst nennt, und an jeder Form, die über eine Liste läuft:

```fuga clean value=2x1[3.0;3.0] size=2x1
(generate (rel 1.0) (fn [p] (+ (seconds now) (float (count (range 3))))))
```

```fuga clean value=2x1[1.75;5.25] size=2x1
(let [xs [1.0 2.0 4.0]]
  (generate (rel 1.0) (fn [p]
    (* p.uv.x (sum (for-each [x xs] (+ x (seconds now))))))))
```

```fuga clean value=2x1[2.0;4.0] size=2x1
(let [xs [1.0 2.0 4.0]]
  (generate (rel 1.0) (fn [p]
    (match (find xs (fn [x] (< (+ (seconds now) (* 4.0 p.uv.x)) x)))
      ((Some x) x)
      (_ 0.0)))))
```

Auch wo ein Operator der Bibliothek die Funktion ist, und wo der Text aus der Liste nur einen Platz liest:

```fuga clean value=2x1[3.0;3.0] size=2x1
(let [xs [1.0 3.0 2.0]]
  (generate (rel 1.0) (fn [p]
    (+ (* 0.0 (seconds now)) (fold p.uv.x (bounded xs 4) max)))))
```

```fuga clean value=2x1[3.25;3.75] size=2x1
(let [xs [1.0 3.0 2.0]]
  (generate (rel 1.0) (fn [p]
    (+ (seconds now) p.uv.x (or-else (at (bounded xs 4) 1) 0.0)))))
```

Ebenso im Körper eines `for-each` über einen Pool auf der GPU und in einem Operator oder einer Methode, die ein GPU-Körper aufruft, auch durch Liften über ein Raster oder wo die Bibliothek Texel für Texel mischt:

```fuga clean value=gpu<3.0|3.0>
(let [xs [1.0 2.0]
      ps (pool Float :capacity 2 :init (fn [i] 1.5))]
  (for-each [q ps]
    (fold q xs (fn [s x] (+ s (* x (+ (seconds now) 0.5)))))))
```

```fuga clean value=2x1[0.03125;0.09375] size=2x1
(defop kette [(x Float) (n Int) (t Float)] -> Float
  (iterate x n (fn [y i] (* y (+ t 0.5))) :max 8))
(generate (rel 1.0) (fn [p] (kette p.uv.x 3 (seconds now))))
```

```fuga clean value=2x1[0.03125;0.09375] size=2x1
(defop kette [(x Float) (n Int) (t Float)] -> Float
  (iterate x n (fn [y i] (* y (+ t 0.5))) :max 8))
(kette (generate (rel 1.0) (fn [p] p.uv.x)) 3 (seconds now))
```

```fuga clean value=2x1[0.03125;0.09375] size=2x1
(defrecord W (x Float))
(instance Lerp W (lerp [a b t] (W :x (iterate a.x 3 (fn [y i] (* y (+ t 0.5)))))))
(let [a (generate (rel 1.0) (fn [p] (W :x p.uv.x)))
      b (lerp a (fill (rel 1.0) (W :x 1.0)) (min 1.0 (seconds now)))]
  (generate (rel 1.0) (fn [p] (let [w (texel b p.px)] w.x))))
```

```fuga clean value=gpu<0.125|0.125>
(defrecord W (x Float))
(instance Lerp W (lerp [a b t] (W :x (iterate a.x 3 (fn [y i] (* y (+ t 0.5)))))))
(let [ps (pool Float :capacity 2 :init (fn [i] 1.0))
      ws (for-each [q ps] (lerp (W :x q) (W :x 2.0) (min 1.0 (seconds now))))]
  (for-each [w ws] w.x))
```

```fuga clean value=2x1[0.53125;0.59375] size=2x1
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell Float (hell [x] (+ 0.5 (fold x (range 3) (fn [y i] (* y 0.5))))))
(generate (rel 1.0) (fn [p] (+ (* 0.0 (seconds now)) (hell p.uv.x))))
```

Auf der CPU ist derselbe `fold` nicht klein ([[INCR-17]]):

```fuga finding=W-KOSTEN-02@2 value=7.0
(let [xs [1.0 2.0 4.0] t (seconds now)]
  (fold 0.0 xs (fn [s x] (+ s (* x (+ t 1.0))))))
```

Rechnet ein Operator an einer Stelle auf der GPU und an einer anderen auf der CPU, ist die Schleife in ihm hier klein und dort nicht ([[INCR-15]]), und auch ihre Rate hat jede Seite für sich ([[INCR-28]]). Hier steht, was die CPU rechnet, und nur das Bild bewegt sich:

```fuga clean size=2x1 value=2x1[6.28125;6.34375]
(defop kette [(x Float) (n Int) (t Float)] -> Float
  (iterate x n (fn [y i] (* y (+ t 0.5))) :max 8))
(let [a (kette 1.0 2 2.0)]
  (generate (rel 1.0) (fn [p] (+ a (kette p.uv.x 3 (seconds now))))))
```

Ein Operator, den nichts aufruft, rechnet auf der CPU, und mit ihm, was er aufruft:

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@2 size=2x1 value=2x1[0.25;0.75]
(defop kette [] -> Float (iterate 1.0 3 (fn [y i] (* y (seconds now)))))
(defop g [] -> Float (kette))
(generate (rel 1.0) (fn [p] (+ p.uv.x (kette))))
```

Eine Funktion, die an einen Parameter geht, rechnet dort, wo der Operator sie aufruft, nicht dort, wo sie steht. Diese hier läuft nur je Texel. Ob der Aufruf von `malt` klein ist, weiß das Modell nicht, denn das hängt an der Funktion, die `f` nennt (Kasten `small-instances`):

```fuga clean open=small-instances size=2x1
(defop malt [(f (Fn [Float] Float))] -> (Texture Float)
  (generate (rel 1.0) (fn [p] (f p.uv.x))))
(let [t (seconds now)]
  (malt (fn [x] (fold x (range 3) (fn [y i] (* y (+ t 0.5)))))))
```

Ein `let`, das die Funktion nur weitergibt, führt sie nicht aus:

```fuga clean size=2x1 value=2x1[0.03125;0.09375]
(defop malt [(f (Fn [Float] Float))] -> (Texture Float)
  (generate (rel 1.0) (fn [p] (f p.uv.x))))
(every-when true (malt (let [t (seconds now)] (fn [x] (fold x (range 3) (fn [y i] (* y (+ t 0.5))))))))
```

Ruft ein Operator auf beiden Seiten auf, was sein Parameter nennt, zählt für jede Funktion nur die Seite des Aufrufs, der sie gibt, hier für `kette` die GPU:

```fuga clean value=gpu<2.0|2.0>
(defop anw [(f (Fn [Float] Float)) (x Float)] -> Float (f x))
(let [ps (pool Float :capacity 2 :init (fn [i] 1.5))
      a (anw (fn [x] (+ x 1.0)) 1.0)
      kette (fn [x] (iterate x 3 (fn [y i] (* y (seconds now)))))]
  (every-when true (for-each [q ps] (+ a (anw kette q)))))
```

Ebenso zählt, wo ein weiterer Name eines Operators steht, und nicht, wo ein `let` ihn vergibt:

```fuga clean size=2x1 value=2x1[3.40625;3.46875]
(defop kette [(x Float) (t Float)] -> Float (iterate x 3 (fn [y i] (* y (+ t 0.5)))))
(let [h kette
      a (kette 1.0 1.0)]
  (generate (rel 1.0) (fn [p] (+ a (h p.uv.x (seconds now))))))
```

Lässt ein Loch offen, ob ein Aufruf in einem GPU-Körper diese Methode nimmt, ändert das nichts an dem, was die CPU sicher rechnet:

```fuga finding=W-KOSTEN-02@3 open=rates unfinished=4 size=2x1
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell Float (hell [x] (iterate x (round-int x) (fn [y i] (* y 0.5)) :max 4)))
(let [a (hell (seconds now))]
  (generate (rel 1.0) (fn [p] (hell _))))
```

Ein Loch, in das nur eine andere Methode passt, ändert nichts:

```fuga clean value=2x1[0.03125;0.09375] unfinished=5 size=2x1
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell Float (hell [x] (fold x (range 3) (fn [y i] (* y 0.5)))))
(definterface Kalt [t] (kalt [(x t)] -> t))
(instance Kalt Float (kalt [x] x))
(let [a (kalt _)]
  (generate (rel 1.0) (fn [p] (+ (* 0.0 (seconds now)) (hell p.uv.x)))))
```

Nennt ein GPU-Körper einen Operator nur, zählt er auch neben einem Loch wie einer, den nichts aufruft. Wo er liefe, weiß das Modell nicht (Kasten `rates`), ebenso wenig bei einer Methode, die nur ein Loch in ihr selbst aufrufen kann:

```fuga clean open=rates unfinished=5 size=2x1
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell Float (hell [x] x))
(defop kette [(x Float)] -> Float (iterate x 3 (fn [y i] (* y (seconds now)))))
(defop erstes [(x Float) (f (Fn [Float] Float))] -> Float x)
(generate (rel 1.0) (fn [p] (+ (hell _) (erstes p.uv.x kette))))
```

```fuga clean open=rates unfinished=2
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell Float (hell [x] (+ (iterate x 3 (fn [y i] (* y 0.5))) (hell _))))
(seconds now)
```

Steht das Loch auf der CPU, bleibt die Schleife, was sie dort ist:

```fuga clean value=[4.0|5.0] unfinished=3
(definterface Hell [t] (hell [(x t)] -> t))
(instance Hell Float (hell [x] (fold x (range 3) (fn [y i] (+ y (float i))))))
(let [a (hell _)]
  (for-each [x [1.0 2.0] :key (round-int x)] (hell x)))
```

Der Delegate eines `filter` ist kein GPU-Körper ([[GPU-05]]), auch wo der Pool auf der GPU liegt. Eine Schleife darin ist nicht klein, und der `filter` auch nicht:

```fuga finding=W-KOSTEN-02@3,W-KOSTEN-02@3
(let [xs [1.0 2.0]
      ps (pool Float :capacity 2 :init (fn [i] 1.5))]
  (filter ps (fn [q] (< (fold (seconds now) xs (fn [s x] (+ s x))) q))))
```

Rechnet die Schleife etwas, von dem das Modell nicht weiß, ob es klein ist, hält es an, hier an der Summe über einen Pool (Kasten `gpu-work` in [[71-incremental]]):

```fuga clean open=gpu-work size=2x1
(let [xs [1.0 2.0]
      ps (pool Float :capacity 4 :init (fn [i] 1.5))]
  (generate (rel 1.0) (fn [p]
    (fold (seconds now) xs (fn [s x] (+ s (sum ps)))))))
```

Das gilt auch, wo ein `let` oder ein Operator die Funktion gibt:

```fuga clean open=gpu-work size=2x1
(let [xs [1.0 2.0]
      ps (pool Float :capacity 4 :init (fn [i] 1.5))]
  (generate (rel 1.0) (fn [p]
    (fold (seconds now) xs (let [k 1.0] (fn [s x] (+ s (* k (sum ps)))))))))
```

```fuga clean value=2x1[6.0;6.0] size=2x1
(defop mal [(k Float)] -> (Fn [Float Float] Float) (fn [s x] (+ s (* k x))))
(let [xs [1.0 2.0]]
  (generate (rel 1.0) (fn [p] (fold (seconds now) xs (mal 2.0)))))
```

Ein Operator, der sich in einem GPU-Körper selbst aufruft, bleibt ein Fehler ([[GPU-37]]), auch mit einer Schleife darin, und klein ist er nicht ([[INCR-07]]):

```fuga finding=E-GPU-06@3,W-KOSTEN-02@3 open=rates size=2x1
(defop tief [(x Float)] -> Float
  (if (> x 1.0) x (tief (fold x (range 3) (fn [y i] (+ y 0.5))))))
(generate (rel 1.0) (fn [p] (tief (* p.uv.x (seconds now)))))
```

Welche Funktion ein Parameter nennt, weiß es nicht (Kasten `small-instances`):

```fuga clean open=small-instances size=2x1
(defop malt [(xs (List Float)) (f (Fn [Float Float] Float))] -> (Texture Float)
  (generate (rel 1.0) (fn [p] (fold (seconds now) (bounded xs 4) (let [k 1.0] f)))))
(malt [1.0 2.0] (fn [s x] (+ s x)))
```

## Modell

```python
def loops(node, facts):
    """Does this form count steps or run over a list? In a GPU body its bound stands in the text, else it is a fault there
    (GPU-42, GPU-43)."""
    is_list = lambda e: getattr(final_type(e, typing(facts)), 'name', None) == 'List'
    return node.items[0].text in ('iterate', 'iterate-until') or any(map(is_list, (node, *node.items[1:])))


def written_on_the_gpu(path, facts):
    """Does what stands at this place compute in a GPU body, as the text writes it, or per texel, since the call there is lifted (GPU-05)?"""
    return any(lies_in(path, body) for body in bodies_written(facts)) or lifts(path, facts)


def runs_on(facts):
    """For each defop, method and fn, by its place, the sides on which the program runs it: 'CPU', 'GPU' or both."""
    if 'runs-on' not in facts.notes:                      # once: every loop asks for it
        facts.notes['runs-on'] = {}
        follow([(None, frozenset(), 'CPU')], facts)
        for function in functions(facts):
            begin_with(function, facts)
    return facts.notes['runs-on']


def follow(found, facts):
    """Notes on which side these functions compute, each given by its place, None for what stands in none, with what its names are worth
    and with its side, and those that they run: what is called there, also through a parameter (functions_from in 66-gpu), what a form
    gets that is no way to give it on, and what the library mixes with there, on the GPU where it mixes texel by texel (FADE-52)."""
    given = [e for n in calls_of(facts, lambda head: head not in ('fn', 'defop', 'let')) for e in n.items if is_function(final_type(e, typing(facts)))]
    for around, worth, side in found:                     # it grows while it is read
        facts.notes['runs-on'].setdefault(around, set()).add(side)
        here = lambda path: getattr(function_around(path, facts), 'path', None) == around
        run = [(written_on_the_gpu(call.path, facts), function, call) for call, head in facts.notes.get('calls', []) if here(call.path)
               for function in functions_from(head.path, worth, facts)]
        run += [(written_on_the_gpu(e.path, facts), function, None) for e in given if here(e.path) for function in functions_from(e.path, worth, facts)]
        run += [(texels or written_on_the_gpu(use.path, facts), (form.path, frozenset(), None), None) for use in mixes(facts) if here(use.path)
                for texels in (True, False) for form in ways_led(use, worth, facts, texels)]
        begun = [(function[0], known, 'GPU' if gpu else side) for gpu, function, call in run for place, known in bodies_of(function, facts, call, worth)]
        found += [entry for entry in dict.fromkeys(begun) if entry not in found]


def begin_with(function, facts):
    """Follows a function that nothing runs: where a call stands of which a hole leaves open whether it leads there (FIND-17), else as
    it is written."""
    if function.path not in facts.notes['runs-on']:
        facts.notes['runs-on'][function.path] = set()
        calls = [u.path for u in facts.uses if left_open(u, facts) and any(m is function for m in led_to(u, facts))]
        sides = set().union(*(computes_on(p, facts) for p in calls)) or computes_on(function.path, facts)
        follow([(function.path, known, side) for side in sorted(sides) for place, known in bodies_of((function.path, frozenset(), None), facts)], facts)


def computes_on(path, facts):
    """The sides on which the part at this place computes: as the text writes it, or where the function runs in whose body it stands."""
    if written_on_the_gpu(path, facts):
        return {'GPU'}
    around, runs = function_around(path, facts), runs_on(facts)
    if around is None:
        return {'CPU'}
    begin_with(around, facts)
    return runs[around.path]


def function_around(path, facts):
    """The fn, the defop or the method whose body this place stands in, the innermost one."""
    return max((f for f in functions(facts) if lies_in(path, f.path) and path != f.path), key=lambda f: len(f.path), default=None)


def named_on(function, facts, side):
    """Of the places where a function is named (named_at) those on this side, one that gives it a further name where that name stands; all
    of them where there is none, since what it reads there of its parameters comes from here."""
    places, calls = named_at(function, facts), {head.path: call.path for call, head in facts.notes.get('calls', [])}
    stands = {p: [u.path for u in uses_through(p, facts)] or [p] for p in places}
    return [p for p in places if any(side in computes_on(calls.get(at, at), facts) for at in stands[p])] or places
```
