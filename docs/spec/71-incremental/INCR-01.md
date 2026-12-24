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

Eine Bindung, die niemand braucht, wird nicht gerechnet; was sie rechnen würde, ist nicht endlich, und das Modell hält trotzdem nicht an:

```fuga clean value=1,1,1,1
(let [a (* 340282346638528859811704183484516925440.0 2.0)]
  1)
```

Nur ein Zweig braucht `x`, und der läuft nicht:

```fuga clean value=0.0,0.0,0.0,0.0
(let [x (* 340282346638528859811704183484516925440.0 2.0)]
  (if false x 0.0))
```

Braucht `main` den Namen, wird die Bindung gerechnet, und das Modell hält an, wo der Wert nicht endlich ist ([[NUM-10]]):

```fuga clean open=non-finite
(let [x (* 340282346638528859811704183484516925440.0 2.0)]
  (if true x 0.0))
```

Auch ein Zweig eines `match` ist ein Kontext mit einem Bit ([[ENTER-02]]). Es läuft ab dem ersten Tick, obwohl erst der zweite `w` braucht, und dort ist `(entered?)` nicht mehr wahr:

```fuga clean value=0,8,8,8
(defenum Phase (A) (B))
(let [t (+ (prev t 0) 1)
      w (match (A) ((A) (if (entered?) 7 8)) ((B) 0))]
  (if (= t 1) 0 w))
```

Eine Zelle ist ein Anfang eines Wegs: Sie läuft, auch wenn niemand ihren Wert braucht ([[INCR-27]]), und mit ihr, was in ihrer Bindung steht, ebenso eine Wirkung ([[EFFECT-08]]).

## Modell

Eine Bindung eines `let` wartet, bis jemand ihren Namen liest, und rechnet dann einmal im Tick ([[LET-05]]). Welche Bindungen warten, gibt der Prüfer dem Lauf mit den Typen mit: jede, deren Zelle kein `prev` liest und in der kein Anfang eines Wegs liegt, keine Zelle, kein Kontext mit seinem Bit und keine Wirkung, auch nicht im Körper eines Operators, den sie aufruft oder als Funktion nennt. Ein `prev` auf einen Namen, der außerhalb gebunden ist, liest dessen Zelle und legt keine an; ebenso liest `(entered?)` das Bit eines Kontexts, der außerhalb entsteht ([[INCR-09]]). Einen Kontext mit eigenem Bit öffnen ein Zweig, ein Element und der Körper eines `every-when` oder eines `reset-when`; im Körper eines Operators liest `(entered?)` das Bit um den Aufruf ([[ENTER-02]]). Wie eine Funktion schreibt eine Bindung, die wartet, dass die oberste Ebene läuft, denn sie kann deren Bit später im Tick lesen ([[ENTER-03]], [[FN-03]]).

```python
def nodes_in(node):
    """The node and every node in it."""
    yield node
    for kid in getattr(node, 'items', ()):
        yield from nodes_in(kid)


def reach(path, facts, sure=False):
    """Where a part of the program computes: the part itself, and the body of each defop or method whose name stands in
    it, as a call or as a function value, also through those. sure: only where the type says which method it is."""
    todo, seen = [path], []
    while todo:
        p = todo.pop()
        if p not in seen:
            seen.append(p)
            todo += [form.path for use in facts.uses if lies_in(use.path, p) for forms in [leads(use, facts)]
                     if len(forms) == 1 or not sure for form in forms]
    return seen


CONTEXTS = ('if', 'when', 'match', 'xfade', 'for-each', 'every-when', 'every', 'reset-when')   # from their third part on, a context of its own


def arises(trees, top, place):
    """Does a context arise between the part at top and the place in it: a branch, an element, the body of an
    every-when or of a reset-when?"""
    here = node_at(trees, top)
    for k in place[len(top):]:
        if is_call(here) and here.items[0].text in CONTEXTS and k >= 2:
            return True
        here = here.items[k]
    return False


def own_bit(path, place, reached, facts, trees, seen=()):
    """Does the (entered?) at this place, where the part computes, read the bit of a context that arises in the part?
    In the body of a defop it reads the bit around the call (ENTER-02); a circle of calls counts as arising."""
    if lies_in(place, path):
        return arises(trees, path, place)
    return place in seen or any(arises(trees, d.path, place) or own_bit(path, u.path, reached, facts, trees, seen + (place,))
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
    """For the run: each binding of a let that waits until someone needs it, by the place of its expression."""
    facts = gather(trees)
    looked = {(u.binding.place, u.binding.name) for u in facts.uses if u.in_prev and u.binding is not None}
    return {(WAITS, e.path): True for tree in trees for node in nodes_in(tree) if is_call(node) and node.items[0].text == 'let'
            and let_parts(node) for n, e in zip(*let_parts(node)[:2]) if (node.path, n.text) not in looked and not rooted(e.path, facts, trees)}


TYPED.append(waiting)
WAITED.append(top_level_runs)     # like a fn: what waits may read the bit of the top level later in the tick (ENTER-03)
```
