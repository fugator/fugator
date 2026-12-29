---
type: rule
id: SWAP-28
title: "Ein Pool mit anderer Kapazität"
status: proposed
source: "korpus/befunde.md E17 Regel 10"
---
# SWAP-28 Ein Pool mit anderer Kapazität

> Kapazität wächst: Plätze bleiben (Ergänzung zu E11); schrumpft: Bestätigung bei Bestand.

Aus E17 Regel 10, letzter Satz. E11 sagte „Kapazität fest (Änderung setzt zurück)“; nach F3 in kern 10.1 gilt E17. „Bestand“ ist alles nicht Flüchtige (`nd-abschluss.md`, Abschnitt 1), also jede Zelle auf der CPU ([[SWAP-12]]). Welche Kapazität ein Pool in einer Zelle nach dem Swap hat, sagt die `:capacity` des `pool`, aus dem er kommt, in der neuen Fassung. Aus 2 werden hier 4: Die zwei Teile behalten ihren Platz, und `append` füllt die neuen. Leer sind die, weil der Pool kein `:init` hat ([[COLL-14]]); womit sie sonst beginnen, sagt [[SWAP-32]]:

```fuga clean value=<10|_>,<10|20>,<10|20>,<10|20|40|_>,<10|20|40|50>
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 2 :domain :cpu)) [(* 10 t)])]
  ps)
;; === swap 3
(let [t (+ (prev t 0) 1)
      ps (append (prev ps (pool Int :capacity 4 :domain :cpu)) [(* 10 t)])]
  ps)
```

Aus 5 werden 2. Ohne Bestätigung wird der Swap abgelehnt ([[SWAP-14]]), und Fassung A rechnet weiter:

```fuga clean value=1,2,3,4,5,5
(defrecord Teil (x Int))
(let [ps (append (prev ps (pool Teil :capacity 5 :domain :cpu)) [(Teil :x 1)])] (count ps))
;; === swap 3
(defrecord Teil (x Int))
(let [ps (append (prev ps (pool Teil :capacity 2 :domain :cpu)) [(Teil :x 1)])] (* 10 (count ps)))
```

Mit `confirm` gilt er; welche Plätze dann bleiben, sagt [[SWAP-31]]:

```fuga clean value=1,2,3,20,20,20
(defrecord Teil (x Int))
(let [ps (append (prev ps (pool Teil :capacity 5 :domain :cpu)) [(Teil :x 1)])] (count ps))
;; === swap 3 confirm
(defrecord Teil (x Int))
(let [ps (append (prev ps (pool Teil :capacity 2 :domain :cpu)) [(Teil :x 1)])] (* 10 (count ps)))
```

Der Zustand eines Elements bleibt mit seinem Platz, und die Reihenfolge, in der die Plätze belegt wurden, auch: Mit `:overflow :ring` kommt das neue Element nach dem Swap zuerst auf den freien Platz und dann auf den ältesten ([[COLL-26]]):

```fuga clean value=<1|_>,<2|1>,<1|2>,<2|3|1>,<3|1|2>
(let [ps (append (prev ps (pool Int :capacity 2 :domain :cpu :overflow :ring)) [1])]
  (for-each [p ps] (let [n (+ (prev n 0) 1)] n)))
;; === swap 3
(let [ps (append (prev ps (pool Int :capacity 3 :domain :cpu :overflow :ring)) [1])]
  (for-each [p ps] (let [n (+ (prev n 0) 1)] n)))
```

Die Zahl darf auch aus einem Namen, einer Rechnung oder dem Aufruf kommen. Hier wächst nur der Pool von `a`; der von `b` bekommt dieselben 2 Plätze, anders geschrieben:

```fuga clean value=11,22,22,32,42
(defop teile [(n Int)] -> Int
  (let [k (+ n 1)
        ps (append (prev ps (pool Int :capacity k :domain :cpu)) [1])]
    (count ps)))
(let [a (teile 1) b (teile 1)] (+ (* 10 a) b))
;; === swap 3
(defop teile [(n Int)] -> Int
  (let [k (+ n 1)
        ps (append (prev ps (pool Int :capacity k :domain :cpu)) [1])]
    (count ps)))
(let [a (teile 3) b (teile (- 2 1))] (+ (* 10 a) b))
```

Der Aufruf darf selbst in einem anderen Operator stehen, und der Pool in einem Element:

```fuga clean value=2,2,2,4,6
(defop teile [(n Int)] -> Int
  (sum (for-each [x [1 2]] (let [ps (append (prev ps (pool Int :capacity n :domain :cpu)) [x])] (count ps)))))
(defop aussen [(m Int)] -> Int (teile m))
(aussen 1)
;; === swap 3
(defop teile [(n Int)] -> Int
  (sum (for-each [x [1 2]] (let [ps (append (prev ps (pool Int :capacity n :domain :cpu)) [x])] (count ps)))))
(defop aussen [(m Int)] -> Int (teile m))
(aussen 3)
```

Ebenso aus dem `:default` eines Parameters, für jeden Aufruf, der ihn nicht nennt:

```fuga clean value=11,22,23,33,43
(defop teile [(k Int) :n (n Int :default 2)] -> Int
  (let [ps (append (prev ps (pool Int :capacity n :domain :cpu)) [1])] (* k (count ps))))
(+ (teile 10) (teile 1 :n 3))
;; === swap 3
(defop teile [(k Int) :n (n Int :default 4)] -> Int
  (let [ps (append (prev ps (pool Int :capacity n :domain :cpu)) [1])] (* k (count ps))))
(+ (teile 10) (teile 1 :n 3))
```

Hält eine Zelle einen Pool, der in jedem Tick aus einem anderen gerechnet wird, bekommt er dessen neue Kapazität. Hier merkt sich `halte` den Pool des letzten Ticks:

```fuga clean value=<1|_>,<1|_>,<1|1>,<1|1|_|_>,<1|1|1|_>
(defop halte [(p a)] -> a (prev p p))
(let [ps (append (prev ps (pool Int :capacity 2 :domain :cpu)) [1])] (halte ps))
;; === swap 3
(defop halte [(p a)] -> a (prev p p))
(let [ps (append (prev ps (pool Int :capacity 4 :domain :cpu)) [1])] (halte ps))
```

Auch der Wert, den ein `every-when` hält, ist eine Zelle:

```fuga clean value=<1|_>,<1|_>,<1|_>,<1|_|_|_>
(let [ps (append (prev ps (pool Int :capacity 2 :domain :cpu)) [1])] (every-when (= 1 2) ps))
;; === swap 3
(let [ps (append (prev ps (pool Int :capacity 4 :domain :cpu)) [1])] (every-when (= 1 2) ps))
```

Ändert der Swap seinen Körper und ist der rein, läuft er einmal ([[EVERY-16]]); der alte Wert geht nicht verloren, er wird neu gerechnet, und eine kleinere Kapazität braucht keine Bestätigung:

```fuga clean value=<_|_|_>,<_|_|_>,<_|_|_>,<_|_>,<_|_>
(every-when (= 1 2) (pool Int :capacity 3 :domain :cpu))
;; === swap 3
(every-when (= 1 2) (pool Int :capacity 2 :domain :cpu))
```

Kann der Wert aus mehreren `pool` kommen, die alle dieselbe Kapazität haben, ist sie klar:

```fuga clean value=<1|_>,<1|2>,<3|_>,<3|4|_>,<3|4|5>
(let [t (+ (prev t 0) 1)
      ps (append (if (= t 3) (pool Int :capacity 2 :domain :cpu) (prev ps (pool Int :capacity 2 :domain :cpu))) [t])]
  ps)
;; === swap 3
(let [t (+ (prev t 0) 1)
      ps (append (if (= t 3) (pool Int :capacity 3 :domain :cpu) (prev ps (pool Int :capacity 3 :domain :cpu))) [t])]
  ps)
```

Ein anderer Pool im selben Ausdruck geht den in der Zelle nichts an, denn `append` füllt sein erstes Argument ([[COLL-22]]). Hier wächst `neu`, der Pool mit dem, was in jedem Tick dazukommt, und in `funken` bleiben es fünf Plätze:

```fuga clean value=<1|_|_|_|_>,<1|2|_|_|_>,<1|2|3|_|_>,<1|2|3|4|4>
(let [t (+ (prev t 0) 1)
      funken (let [neu (append (pool Int :capacity 1 :domain :cpu) [t t])]
               (append (prev funken (pool Int :capacity 5 :domain :cpu)) neu))]
  funken)
;; === swap 3
(let [t (+ (prev t 0) 1)
      funken (let [neu (append (pool Int :capacity 2 :domain :cpu) [t t])]
               (append (prev funken (pool Int :capacity 5 :domain :cpu)) neu))]
  funken)
```

Ein Pool, den ein Operator oder ein Fall eines `match` gibt, bekommt die Kapazität von dort:

```fuga clean value=<1|_>,<1|2>,<3|_>,<3|4|_>,<3|4|5>
(defop neu-ab [(wann (Option Int)) (xs a) (leer a)] -> a (match wann ((Some x) leer) ((None) xs)))
(let [t (+ (prev t 0) 1)
      leer (pool Int :capacity 2 :domain :cpu)
      ps (append (neu-ab (if (= t 3) (Some t) (None)) (prev ps leer) leer) [t])]
  ps)
;; === swap 3
(defop neu-ab [(wann (Option Int)) (xs a) (leer a)] -> a (match wann ((Some x) leer) ((None) xs)))
(let [t (+ (prev t 0) 1)
      leer (pool Int :capacity 3 :domain :cpu)
      ps (append (neu-ab (if (= t 3) (Some t) (None)) (prev ps leer) leer) [t])]
  ps)
```

Kann der Wert der Zelle aus mehreren `pool` kommen, die nicht dieselbe Kapazität haben, oder führt der Weg zur Zahl weiter, als das Modell ihn verfolgt ([[SWAP-24]]), hält es an, wo der Swap daran etwas ändert (Kasten `shapes` in [[69-swap]]):

```fuga clean open=shapes ticks=4
(let [t (+ (prev t 0) 1)
      ps (if (= t 9) (pool Int :capacity 3 :domain :cpu) (append (prev ps (pool Int :capacity 2 :domain :cpu)) [t]))]
  ps)
;; === swap 3
(let [t (+ (prev t 0) 1)
      ps (if (= t 9) (pool Int :capacity 5 :domain :cpu) (append (prev ps (pool Int :capacity 2 :domain :cpu)) [t]))]
  ps)
```

```fuga clean open=shapes ticks=4
(let [ps (append (pool Int :capacity 2 :domain :cpu) [7])]
  (every-when (= 1 2) (prev ps (pool Int :capacity 3 :domain :cpu))))
;; === swap 3
(let [ps (append (pool Int :capacity 4 :domain :cpu) [7])]
  (every-when (= 1 2) (prev ps (pool Int :capacity 3 :domain :cpu))))
```

```fuga clean open=shapes ticks=4
(let [t (+ (prev t 0) 1)
      leer (fn [n] (pool Int :capacity 2 :domain :cpu))
      ps (append (if (= t 4) (leer t) (prev ps (pool Int :capacity 2 :domain :cpu))) [t])]
  ps)
;; === swap 2
(let [t (+ (prev t 0) 1)
      leer (fn [n] (pool Int :capacity 3 :domain :cpu))
      ps (append (if (= t 4) (leer t) (prev ps (pool Int :capacity 2 :domain :cpu))) [t])]
  ps)
```

```fuga clean open=shapes ticks=4
(defrecord Mass (kap Int))
(let [m (Mass :kap 2)
      ps (append (prev ps (pool Int :capacity m.kap :domain :cpu)) [1])]
  ps)
;; === swap 3
(defrecord Mass (kap Int))
(let [m (Mass :kap 5)
      ps (append (prev ps (pool Int :capacity m.kap :domain :cpu)) [1])]
  ps)
```

Auch wo die Zahl von einer anderen Island kommt, zählt, was diese schreibt:

```fuga clean open=shapes ticks=4
(defisland a :tick 60 :out [(n Int :init 5)] (send 5 -> n))
(let [ps (append (prev ps (pool Int :capacity (port a n) :domain :cpu)) [1])] ps)
;; === swap 3
(defisland a :tick 60 :out [(n Int :init 2)] (send 2 -> n))
(let [ps (append (prev ps (pool Int :capacity (port a n) :domain :cpu)) [1])] ps)
```

Und wo zwei Namen ihre Zahlen tauschen:

```fuga clean open=shapes ticks=4
(let [a 2
      b 5
      ps (append (prev ps (pool Int :capacity (if true b a) :domain :cpu)) [1])]
  ps)
;; === swap 3
(let [a 5
      b 2
      ps (append (prev ps (pool Int :capacity (if true b a) :domain :cpu)) [1])]
  ps)
```

Ebenso, wo der Pool in einer Liste oder einem Enum steht oder ein `retain` ihn hält:

```fuga clean open=shapes ticks=4
(let [r (prev r [(pool Int :capacity 2 :domain :cpu)])] (count r))
;; === swap 3
(let [r (prev r [(pool Int :capacity 3 :domain :cpu)])] (count r))
```

```fuga clean open=shapes ticks=4
(let [r (Some (pool Int :capacity 2 :domain :cpu))]
  (match r ((Some p) (count (prev p p))) ((None) 0)))
;; === swap 3
(let [r (Some (pool Int :capacity 3 :domain :cpu))]
  (match r ((Some p) (count (prev p p))) ((None) 0)))
```

```fuga clean open=shapes ticks=4
(let [t (+ (prev t 0) 1)]
  (for-each [r (retain (if (< t 3) [(pool Int :capacity 3 :domain :cpu)] []) :key (fn [x] 1) :for 1.0)] r.value))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (for-each [r (retain (if (< t 3) [(pool Int :capacity 2 :domain :cpu)] []) :key (fn [x] 1) :for 1.0)] r.value))
```

Und wo der Wert noch aus einer früheren Fassung stammt: Hier wartet der Körper nach dem ersten Swap darauf zu laufen, und nach dem zweiten ist er nicht mehr rein ([[EVERY-16]]):

```fuga clean open=shapes ticks=4
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0 (count (every-when (= t 1) (append (pool Int :capacity 3 :domain :cpu) [t])))))
;; === swap 2
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0 (count (every-when (= t 1) (append (pool Int :capacity 2 :domain :cpu) [t])))))
;; === swap 3
(let [t (+ (prev t 0) 1)]
  (if (= t 3) 0 (count (every-when (= t 1) (append (pool Int :capacity 2 :domain :cpu) [(prev t 0)])))))
```

Ändert der Swap dort nichts, läuft der Pool weiter:

```fuga clean value=1,2,2,20,20
(defrecord Mass (kap Int))
(let [m (Mass :kap 2)
      ps (append (prev ps (pool Int :capacity m.kap :domain :cpu)) [1])]
  (count ps))
;; === swap 3
(defrecord Mass (kap Int))
(let [m (Mass :kap 2)
      ps (append (prev ps (pool Int :capacity m.kap :domain :cpu)) [1])]
  (* 10 (count ps)))
```

```fuga clean value=<1|_>,<1|2>,<_|_|_>,<4|_|_>,<4|50|_>
(let [t (+ (prev t 0) 1)
      ps (if (= t 3) (pool Int :capacity 3 :domain :cpu) (append (prev ps (pool Int :capacity 2 :domain :cpu)) [t]))]
  ps)
;; === swap 4
(let [t (+ (prev t 0) 1)
      ps (if (= t 3) (pool Int :capacity 3 :domain :cpu) (append (prev ps (pool Int :capacity 2 :domain :cpu)) [(* 10 t)]))]
  ps)
```

```fuga clean value=0,0,0,7,7
(let [r (Some (pool Int :capacity 2 :domain :cpu))]
  (match r ((Some p) (count (prev p p))) ((None) 0)))
;; === swap 3
(let [r (Some (pool Int :capacity 2 :domain :cpu))]
  (match r ((Some p) (+ 7 (count (prev p p)))) ((None) 0)))
```

```fuga clean value=[2|0],[2|0],[2|0],[20|0],[20|0]
(let [a (append (pool Int :capacity 2 :domain :cpu) [1 1 1])
      b (pool Int :capacity 3 :domain :cpu)]
  (for-each [p [a b]] (count (prev p p))))
;; === swap 3
(let [a (append (pool Int :capacity 2 :domain :cpu) [1 1 1])
      b (pool Int :capacity 3 :domain :cpu)]
  (for-each [p [a b]] (* 10 (count (prev p p)))))
```

Ein Loch gibt keinen Pool ([[HOLE-01]]); hier kommt der in der Zelle allein aus dem anderen Teil des `prev`:

```fuga finding=W-ZUSTAND-03@1,W-ZUSTAND-03@3 value=_,0,0,1 unfinished=1,3
(count (prev (pool Int :capacity 1 :domain :cpu) _))
;; === swap 3
(+ 1 (count (prev (pool Int :capacity 1 :domain :cpu) _)))
```

Ein Pool auf der GPU ist flüchtig, solange sein Wert nicht in die Logik kommt ([[SWAP-58]], [[SWAP-59]]). Seine Plätze bleiben ebenso, und er darf ohne Bestätigung kleiner werden:

```fuga clean value=gpu<1|_>,gpu<1|1>,gpu<1|1|1|_>,gpu<1|1|1|1>,gpu<1>
(let [ps (append (prev ps (pool Int :capacity 2)) [1])] ps)
;; === swap 2
(let [ps (append (prev ps (pool Int :capacity 4)) [1])] ps)
;; === swap 4
(let [ps (append (prev ps (pool Int :capacity 1)) [1])] ps)
```

In einer Liste bleibt er, wie er ist, wenn der Swap an ihm nichts ändert:

```fuga clean value=1,1,1,2
(let [r (prev r [(pool Int :capacity 2)])] (count r))
;; === swap 3
(let [r (prev r [(pool Int :capacity 2)])] (+ 1 (count r)))
```

Was gilt, wenn ein Pool den Ort wechselt, sagt [[SWAP-65]].

## Modell

`pool_sources` findet die `pool`, aus denen der Pool einer Zelle kommen kann, jeden mit den Aufrufen darum, denn dieselbe `:capacity` kann in jeder Instanz eine andere Zahl sein. `traced` schreibt einen Ausdruck so um, dass jeder Name durch das ersetzt ist, was ihm seinen Wert gibt. Ist das Ergebnis in beiden Fassungen gleich, hat der Swap an der Kapazität nichts geändert; sonst rechnet `refitted` beide Zahlen aus. Das `:overflow` liest es daneben ab ([[SWAP-33]]): Es gilt das der neuen Fassung, auch für einen Pool, der noch aus einer früheren stammt.

```python
UNTRACED = '?'                        # begins what traced writes where the model does not follow a value further


def contents(value):
    """A value and everything in it: what stands in a list, what a case carries, what a retain keeps."""
    yield value
    for part in value if isinstance(value, tuple) else getattr(value, '__dict__', {}).values():
        yield from contents(part)


def given_in(b, calls, side):
    """What gives a name its value in an instance, and the calls around that: what its let binds it to, or what the
    innermost call hands the parameter; None where the model follows it no further."""
    value = b and bound_value(side.nodes[b.place], b.name)
    if value:
        return value, calls
    handed = b and calls and arguments_of(b, side, calls[-1])
    return (handed[0], calls[:-1]) if handed else None


def origin(node, calls, side):
    """The expression that gives an expression in an instance its value, over any names, and the calls around that."""
    got = is_name(node) and given_in(binding_at(node, side), calls, side)
    return origin(*got, side) if got else (node, calls)


def traced(node, calls, side, read=lambda node: node):
    """An expression in an instance, with each name replaced by what gives it its value; where that leads further than let
    bindings, parameters and operators that compute, everything it may depend on, as a text that no longer computes, each
    expression as `read` gives it."""
    got = is_name(node) and given_in(binding_at(node, side), calls, side)
    if got:
        return traced(*got, side, read)
    if is_literal(node):
        return text_of(node)
    head = isinstance(node, Seq) and built_in(node, side.facts)
    if head in OPERATORS:
        return f"({' '.join([head] + [traced(n, calls, side, read) for n in node.items[1:]])})"
    return ' '.join([UNTRACED] + [as_code(read(n)) for n in [*depended(node, side).values(), *(side.nodes[c] for c in calls)]])


def passed_on(node, side):
    """The expressions a form gets the pool it gives from, one of them or changed: append and filter take their first
    argument, a for-each its collection, a hole gives none; None where the model does not follow it."""
    if is_blank(node):
        return []
    head = built_in(node, side.facts)
    if head in ('append', 'filter'):
        return node.items[1:2]
    if head == 'for-each':
        return [each_parts(node)[0][0][1]]
    if head == 'match':
        return [branch for pattern, branch in match_parts(node)[1]]
    return {'prev': node.items[1:], 'if': node.items[2:], 'let': node.items[-1:], 'do': node.items[-1:],
            'every-when': node.items[-1:], 'reset-when': node.items[-1:], 'delay': node.items[1:2]}.get(head)


def pool_sources(node, calls, side, seen):
    """Each pool form that the pool an expression in an instance gives may come from, or an expression the model does not
    follow to one, with the calls around it, in the order of the text."""
    if (node.path, calls) in seen:
        return []
    seen.append((node.path, calls))
    if is_name(node):
        way = given_in(binding_at(node, side), calls, side)
        ways = way and [way]
    else:
        operator = next((d for c, d in operator_calls(side.facts) if c.path == node.path), None)
        given = [operator.items[-1]] if operator else passed_on(node, side)
        ways = None if node.path in calls else given and [(n, calls + (node.path,) * bool(operator)) for n in given]     # no recursion
    return [(node, calls)] if ways is None else [x for way in ways for x in pool_sources(*way, side, seen)]


def calls_around(cell):
    """The calls of operators around a cell, from outside in."""
    place = cell[0]
    return tuple(written(place[:i]) for i, s in enumerate(place) if s == AT and not isinstance(place[i - 1], tuple))


def cell_sources(cell, side, is_pool):
    """Where the pool in a cell may come from, in one of a readback what it looks back at (GPU-71); of a value that only holds
    one, the expression of the cell."""
    name, calls = cell[1], calls_around(cell)
    reads = [u.path for u in side.facts.uses if u.binding and (cell_place(u.binding, side.facts), u.binding.name) == (site(cell), name)]
    node = side.nodes[(reads or [site(cell)])[0]]
    node = node.items[1] if built_in(node, side.facts) == 'readback' else node
    return pool_sources(node, calls, side, []) if is_pool else [(node, calls)]


@dataclass(frozen=True)
class Written:
    """What a version writes of a pool: the number of its places as traced gives it, its :init, if it has one, with the calls
    around it, and whether it carries :overflow and lies on the CPU."""
    size: str
    ring: bool
    init: tuple
    cpu: bool


def written_pool(node, calls, side, read=lambda node: node):
    """What a pool form says; of any other expression, all it may depend on."""
    options = call_parts(node)[1] if built_in(node, side.facts) == 'pool' else {}
    init = origin(options[':init'], calls, side) if ':init' in options else None
    return Written(traced(options.get(':capacity', node), calls, side, read), ':overflow' in options, init,
                   not pool_on_gpu(node, typing(side.facts)))


def places_in(text):
    """The number of places of a pool, from what traced gives for its :capacity (COLL-14, COLL-63); None where that no
    longer computes."""
    if UNTRACED in text:
        return None
    trees = read(text)
    return bound(evaluate(trees[0], Env({}, {}), Run({}, {}, types=types_of(trees))))


def refitted(value, cell, there, p, exact):
    """What a cell of B takes over of the value of a cell of A, and whether the swap may lose something of it: a pool gets
    the number of places and the :overflow that B writes for it."""
    if not any(isinstance(v, Pool) for v in contents(value)):
        return value, False
    line = p.a.nodes[site(cell)].line
    read_a, read_b = p.reads(p.a), p.reads(p.b)
    old, new = ([written_pool(*x, side, read) for x in cell_sources(c, side, isinstance(value, Pool))]
                for c, side, read in ((cell, p.a, read_a), (there, p.b, read_b)))
    n = isinstance(value, Pool) and len(value.places)
    value = where_it_lies(value, line, old, new)
    before, after = ({places_in(x.size) for x in xs} for xs in (old, new))
    awaits = any(v is AWAITED for v in contents(value))
    kept = n is False or (None in before or n in before) and value.ring in {x.ring for x in old}
    if kept and not awaits and [(x.size, x.ring) for x in old] == [(x.size, x.ring) for x in new]:
        return value, False
    if before != {n} or None in after or len(after) != 1:
        raise Unspecified('shapes', f'welche Kapazität der Pool in Zeile {line} nach dem Swap hat')
    (now,) = after
    if len({x.ring for x in new}) > 1:
        raise Unspecified('shapes', f'welches :overflow für den Pool in Zeile {line} gilt')
    awaited = any(v is AWAITED for v in value.places[:now])
    more = new_place(there, p.b, new, now, texts(old, p.a, read_a) if awaited else None, read_b) if awaited or now > n else EMPTY
    return cut(value, now, more, new[0].ring), loses(value.places[now:], exact)
```
