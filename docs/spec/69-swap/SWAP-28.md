---
type: rule
id: SWAP-28
title: "Ein Pool mit anderer Kapazität"
status: proposed
source: "korpus/befunde.md E17 Regel 10"
---
# SWAP-28 Ein Pool mit anderer Kapazität

> Kapazität wächst: Plätze bleiben (Ergänzung zu E11); schrumpft: Bestätigung bei Bestand.

Aus E17 Regel 10, letzter Satz. E11 sagte „Kapazität fest (Änderung setzt zurück)“; nach F3 in kern 10.1 gilt E17. „Bestand“ ist alles nicht Flüchtige (`nd-abschluss.md`, Abschnitt 1), also jede Zelle auf der CPU ([[SWAP-12]]). Welche Kapazität ein Pool in einer Zelle nach dem Swap hat, sagt die `:capacity` des `pool`, aus dem er kommt, in der neuen Fassung. Aus 2 werden hier 4: Die zwei Teile behalten ihren Platz, und `append` füllt die neuen:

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

Ein anderer Pool im selben Ausdruck geht den in der Zelle nichts an. Hier bekommt `rauch` mehr Platz, und `funken` rechnet mit, wie viele darin sind:

```fuga clean value=<1|_|_|_>,<1|2|_|_>,<1|2|3|_>,<1|2|3|12>
(let [t (+ (prev t 0) 1)
      funken (let [rauch (append (pool Int :capacity 1 :domain :cpu) [7 7 7])]
               (append (prev funken (pool Int :capacity 4 :domain :cpu)) [(* t (count rauch))]))]
  funken)
;; === swap 3
(let [t (+ (prev t 0) 1)
      funken (let [rauch (append (pool Int :capacity 3 :domain :cpu) [7 7 7])]
               (append (prev funken (pool Int :capacity 4 :domain :cpu)) [(* t (count rauch))]))]
  funken)
```

Kann der Wert der Zelle aus mehreren `pool` kommen, die nicht dieselbe Kapazität haben, oder führt der Weg zur Zahl weiter, als das Modell ihn verfolgt ([[SWAP-24]]), hält es an, wo der Swap daran etwas ändert (Kasten `shapes` in [[69-swap]]):

```fuga clean open=shapes ticks=4
(let [t (+ (prev t 0) 1)
      ps (if (= t 2) (pool Int :capacity 3 :domain :cpu) (append (prev ps (pool Int :capacity 2 :domain :cpu)) [t]))]
  ps)
;; === swap 3
(let [t (+ (prev t 0) 1)
      ps (if (= t 2) (pool Int :capacity 5 :domain :cpu) (append (prev ps (pool Int :capacity 2 :domain :cpu)) [t]))]
  ps)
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

Ebenso, wo der Pool in einer Liste oder einem Enum steht:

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

Ein Pool auf der GPU ist kein Bestand; was ein Swap mit ihm macht, gehört zum Kasten `gpu-state`, ebenso ein Pool, den der Swap mit `:domain` auf die GPU legt („Von CPU nach GPU wird hochgeladen, von GPU nach CPU beginnt der Pool neu“, `nd-abschluss.md`, Abschnitt 1):

```fuga clean open=gpu-state ticks=4
(let [ps (append (prev ps (pool Int :capacity 2)) [1])] ps)
;; === swap 3
(let [ps (append (prev ps (pool Int :capacity 5)) [1])] ps)
```

```fuga clean open=gpu-state ticks=4
(let [ps (append (prev ps (pool Int :capacity 2 :domain :cpu)) [1])] ps)
;; === swap 3
(let [ps (append (prev ps (pool Int :capacity 2)) [1])] ps)
```

## Modell

`pools_from` findet die `pool`, aus denen der Wert einer Zelle kommen kann, jeden mit den Aufrufen darum, denn dieselbe `:capacity` kann in jeder Instanz eine andere Zahl sein. `traced` schreibt einen Ausdruck so um, dass jeder Name durch das ersetzt ist, was ihm seinen Wert gibt. Ist das Ergebnis in beiden Fassungen gleich, hat der Swap an der Kapazität nichts geändert; sonst rechnet `refitted` beide Zahlen aus.

```python
UNTRACED = '?'                        # begins what traced writes where the model does not follow a value further


def holds_pool(value):
    """Does a pool lie in the value: the value itself, an item of a list or what a case carries? No record holds one."""
    parts = value if isinstance(value, Items) else getattr(value, 'payload', ())
    return isinstance(value, Pool) or any(holds_pool(v) for v in parts)


def may_hold_pool(node, side):
    """Can the value of an expression hold a pool, as its type shows it: where it names Pool or a type that is not known?"""
    words = ''.join(' ' if c in '()[]' else c for c in side.types.get(node.path, '?')).split()
    return 'Pool' in words or any(w == '?' or w[0].islower() for w in words)


def given_in(b, calls, side):
    """What gives a name its value in an instance, and the calls around that: what its let binds it to, or what the
    innermost call hands the parameter; None where the model follows it no further."""
    value = b and bound_value(side.nodes[b.place], b.name)
    if value:
        return value, calls
    handed = b and calls and arguments_of(b, side, calls[-1])
    return (handed[0], calls[:-1]) if handed else None


def traced(node, calls, side):
    """An expression in an instance, with each name replaced by what gives it its value; where that leads further than let
    bindings, parameters and operators that compute, everything it may depend on, as a text that no longer computes."""
    got = is_name(node) and given_in(binding_at(node, side), calls, side)
    if got:
        return traced(*got, side)
    if is_literal(node):
        return text_of(node)
    head = isinstance(node, Seq) and built_in(node, side.facts)
    if head in OPERATORS:
        return f"({' '.join([head] + [traced(n, calls, side) for n in node.items[1:]])})"
    return ' '.join([UNTRACED] + sorted(text_of(side.nodes[q]) for q in [*depended(node, side), *calls]))


def pools_from(node, calls, side, seen):
    """Each pool form an expression in an instance may get its value from, or a name the model does not follow to one, with
    the calls around it, in the order of the text. No defop makes a pool of its own, since its type cannot be written, so
    its name leads to none, and what a call gives comes from what it is handed."""
    seen.add(node.path)
    if not isinstance(node, Seq):
        b = binding_at(node, side)
        got = is_name(node) and given_in(b, calls, side)
        if got:
            return [] if got[0].path in seen else pools_from(*got, side, seen)
        return [(node, calls)] if b and b.index is not None and b.place not in seen else []
    if built_in(node, side.facts) == 'pool':
        return [(node, calls)]
    parts = let_parts(node)[2] if head_of(node) == 'let' else node.items
    return [x for n in parts if may_hold_pool(n, side) for x in pools_from(n, calls, side, seen)]


def pools_of(cell, side):
    """The pool forms that what a cell holds may come from, each with the calls around it."""
    place, name = cell
    calls = tuple(written(place[:i]) for i, s in enumerate(place) if s == AT and not isinstance(place[i - 1], tuple))
    reads = [u.path for u in side.facts.uses if u.binding and (cell_place(u.binding, side.facts), u.binding.name) == (written(place), name)]
    return pools_from(side.nodes[(reads or [written(place)])[0]], calls, side, set())


@dataclass(frozen=True)
class Written:
    """What a version writes of a pool: the number of its places as traced gives it, and whether it carries :overflow and
    :init and lies on the CPU."""
    size: str
    ring: bool
    init: bool
    cpu: bool


def written_pool(node, calls, side):
    """What a pool form says; of a name, all it may depend on."""
    options = call_parts(node)[1] if built_in(node, side.facts) == 'pool' else {}
    return Written(traced(options.get(':capacity', node), calls, side), ':overflow' in options, ':init' in options,
                   kinds_of(node, side.facts) != {'gpu-pool'})


def places_in(text):
    """The number of places of a pool, from what traced gives for its :capacity (COLL-14, COLL-63)."""
    ((number, effects),) = run_ticks(read(text), 1)
    return bound(number)


def refitted(value, cell, there, p, exact):
    """What a cell of B takes over of the value of a cell of A, and whether the swap may lose something of it: a pool gets
    the number of places that B writes for it."""
    if not holds_pool(value):
        return value, False
    line = p.a.nodes[written(cell[0])].line
    old, new = ([written_pool(*x, side) for x in pools_of(c, side)] for c, side in ((cell, p.a), (there, p.b)))
    if not all(x.cpu for x in new):
        raise Unspecified('gpu-state', f'der Swap legt den Pool in Zeile {line} auf die GPU')
    if [(x.size, x.ring) for x in old] == [(x.size, x.ring) for x in new]:
        return value, False
    sizes = [x.size for x in old + new]
    if (not isinstance(value, Pool) or any(UNTRACED in size for size in sizes) or {places_in(x.size) for x in old} != {len(value.places)}
            or len({places_in(x.size) for x in new}) != 1):
        raise Unspecified('shapes', f'welche Kapazität der Pool in Zeile {line} nach dem Swap hat')
    n = places_in(new[0].size)
    if {x.ring for x in new} != {value.ring}:
        open_question('NR-206', f'ob das geänderte :overflow für den Pool in Zeile {line} gilt')
    if n > len(value.places) and any(x.init for x in new):
        open_question('NR-205', f'was in den neuen Plätzen des Pools in Zeile {line} steht')
    return cut(value, n), loses(value.places[n:], exact)
```
