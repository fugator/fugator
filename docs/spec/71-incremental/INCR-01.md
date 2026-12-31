---
type: rule
id: INCR-01
title: "Gebraucht in diesem Tick"
status: decided
decisions:
  - "[[ADR-0085]]"
source: "kern 7 Nr. 13"
---
# INCR-01 Gebraucht in diesem Tick

> Gerechnet wird nur, was in diesem Tick gebraucht wird: Von einer Senke, einer Wirkung oder einer Zelle, die in diesem Tick läuft, führt ein Weg dorthin, der durch keinen inaktiven Zweig geht.

Der zweite Satz von kern 7 Nr. 13, wörtlich ([[ADR-0085]], F4). Senken sind der Wert von `main`, die Ausgänge einer Island und was eine Wirkung hinausgibt (P7). Ein Zweig, der nicht läuft, ist inaktiv ([[IF-02]]); im Körper eines `every-when`, der nicht läuft, wird nichts gebraucht (P10, [[EVERY-02]]).

Eine Bindung, die niemand braucht, wird nicht gerechnet; was sie rechnen würde, scheitert, und niemand merkt es ([[FAIL-02]]):

```fuga clean value=1,1,1,1
(let [a (+ 1 (raise "x"))]
  1)
```

Nur ein Zweig braucht `x`, und der läuft nicht:

```fuga clean value=0.0,0.0,0.0,0.0
(let [x (raise "x")]
  (if false x 0.0))
```

Braucht `main` den Namen, wird die Bindung gerechnet und scheitert:

```fuga clean value=_
(let [x (raise "x")]
  (if true x 0.0))
```

Auch ein Zweig eines `match` ist ein Kontext mit einem Bit ([[ENTER-02]]). Es läuft ab dem ersten Tick, obwohl erst der zweite `w` braucht, und dort ist `(entered?)` nicht mehr wahr:

```fuga clean value=0,8,8,8
(defenum Phase (A) (B))
(let [t (+ (prev t 0) 1)
      w (match (A) ((A) (if (entered?) 7 8)) ((B) 0))]
  (if (= t 1) 0 w))
```

Ein `reset-when` ist kein solcher Kontext ([[ENTER-07]]): `(entered?)` in seinem Körper liest das Bit um das `reset-when`, und das entsteht nicht in der Bindung. Sie wird gerechnet, sobald `main` sie braucht, im dritten Tick:

```pycon
>>> report('''(let [t (+ (prev t 0) 1)
...       a (reset-when true [(entered?)])]
...   (if (< t 3) [] a))''')
- - L S  [(entered?)]
L S - -  []
```

Braucht sie niemand, stört auch nicht, was sie ergäbe, und ein Operator, der sich nur in ihr aufriefe, ruft sich nie auf:

```fuga clean value=1,1
(let [a (reset-when true (= (/ 1.0 0.0) (if (entered?) 1.0 2.0)))]
  1)
```

```fuga clean value=0.5,0.5
(defop f [(x Float)] -> Float
  (reset-when true (let [y (f x)] (if (entered?) 0.5 0.5))))
(f 0.5)
```

Eine Zelle ist ein Anfang eines Wegs: Sie läuft, auch wenn niemand ihren Wert braucht ([[INCR-27]]), und mit ihr, was in ihrer Bindung steht, ebenso eine Wirkung ([[EFFECT-08]]). Was neben ihr steht, stört niemanden, der es nicht braucht, hier eine Zelle in einem Zweig, der nie läuft, neben einer Zahl, die nicht endlich ist:

```fuga finding=W-ZUSTAND-03@1 value=1,1
(let [x (+ (if false (prev (+ 1.0 1.0) 0.0) 0.0) (/ 1.0 0.0))]
  1)
```

## Modell

Eine Bindung eines `let` wartet, bis jemand ihren Namen liest, und rechnet dann einmal im Tick ([[LET-05]]); ebenso wartet, was hinter dem `:resize` eines `prev` steht, bis ein Bild umzurechnen ist ([[SWAP-64]]). Welche Bindungen warten, gibt der Prüfer dem Lauf mit den Typen mit: jede, deren Zelle kein `prev` liest und in der kein Anfang eines Wegs liegt, keine Zelle, kein Kontext mit seinem Bit und keine Wirkung, auch nicht im Körper eines Operators, den sie aufruft oder als Funktion nennt. Ein `prev` auf einen Namen, der außerhalb gebunden ist, liest dessen Zelle und legt keine an; ebenso liest `(entered?)` das Bit eines Kontexts, der außerhalb entsteht ([[INCR-09]]). Einen Kontext mit eigenem Bit öffnen ein Zweig, ein Element und der Körper eines `every-when`; ein `reset-when` öffnet keinen ([[ENTER-07]]), und im Körper eines Operators liest `(entered?)` das Bit um den Aufruf ([[ENTER-02]]). Wie eine Funktion schreibt eine Bindung, die wartet, dass die oberste Ebene läuft, denn sie kann deren Bit später im Tick lesen ([[ENTER-03]], [[FN-03]]).

```python
def nodes_in(node):
    """The node and every node in it."""
    yield node
    for kid in getattr(node, 'items', ()):
        yield from nodes_in(kid)


def reach(path, facts, leading=leads):
    """Where a part of the program computes: the part itself, and the body of each defop or method whose name stands in
    it, as a call or as a function value, also through those. leading: which ones a name leads to."""
    todo, seen = [path], []
    while todo:
        p = todo.pop()
        if p not in seen:
            seen.append(p)
            todo += [form.path for use in facts.uses + mixes(facts) if lies_in(use.path, p) for form in leading(use, facts)]
    return seen


def arises(trees, top, place, facts):
    """Does a context arise between the part at top and the place in it (contexts_between in 50-fn)? The body of a reset-when
    is none (ENTER-07)."""
    return any(text_of(node_at(trees, c.path[:-1]).items[0]) != 'reset-when'
               for c in contexts_between(node_at(trees, top), node_at(trees, place), facts))


def own_bit(path, place, reached, facts, trees, seen=()):
    """Does the (entered?) at this place, where the part computes, read the bit of a context that arises in the part?
    In the body of a defop it reads the bit around the call (ENTER-02); a circle of calls counts as arising."""
    if lies_in(place, path):
        return arises(trees, path, place, facts)
    return place in seen or any(arises(trees, d.path, place, facts) or own_bit(path, u.path, reached, facts, trees, seen + (place,))
                                for u, d in operator_names(facts) if lies_in(place, d.path) and any(lies_in(u.path, r) for r in reached))


def rooted(path, facts, trees):
    """Does a path of INCR-01 begin where this part computes: at a cell that arises there, also the bit of a context,
    at an effect?"""
    reached = reach(path, facts)
    own = [p.place for p in facts.notes.get('prevs', []) if p.target is None or p.target.binding is None
           or any(lies_in(p.target.binding.place, r) for r in reached)]
    places = own + [n.path for n in facts.notes.get('every-whens', []) + facts.notes.get('effects', [])]
    places += [n.path for n, what in library_cells(facts)]
    places += [n.path for n in facts.notes.get('entered', []) if own_bit(path, n.path, reached, facts, trees)]
    return any(lies_in(place, r) for r in reached for place in places)


@functools.lru_cache(maxsize=32)
def waiting(trees):
    """For the run: each binding of a let that waits until someone needs it, by the place of its expression, and so what
    stands behind the :resize of a prev."""
    facts = gather(trees)
    looked = {(u.binding.place, u.binding.name) for u in facts.uses if u.in_prev and u.binding is not None}
    calls = [node for tree in trees for node in nodes_in(tree) if is_call(node)]
    wait = [e.path for node in calls if node.items[0].text == 'let' and let_parts(node) for n, e in zip(*let_parts(node)[:2])
            if (node.path, n.text) not in looked]
    wait += [node.items[4].path for node in calls if without_resize(node) is not node]
    return {(WAITS, path): True for path in wait if not rooted(path, facts, trees)}


TYPED.append(waiting)
WAITED.append(top_level_runs)     # like a fn: what waits may read the bit of the top level later in the tick (ENTER-03)
```
