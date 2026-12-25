---
type: rule
id: FAIL-38
title: "Hinweis: Hier gibt es nichts zu fangen"
status: decided
diagnostic: W-HINWEIS-31
decisions:
  - "[[ADR-0125]]"
---
# FAIL-38 Hinweis: Hier gibt es nichts zu fangen

> Steht in einem `try` oder `catch` nichts, was scheitern kann, kein Loch, keine Rekursion, keine Größe, die erst zur Laufzeit feststeht, und kein Name, dessen Wert fehlen kann, gibt `check` einen Hinweis.

Satz S10b zu P10 ([[ADR-0125]]):

```fuga finding=W-HINWEIS-31@1 value=3
(try (+ 1 2) :else 0)
```

```fuga finding=W-HINWEIS-31@1 value=3
(match (catch (+ 1 2)) ((Ok v) v) ((Err _) 0))
```

Ein Loch, eine Rekursion und ein Name, hinter dem etwas scheitern kann, sind Gründe zu fangen:

```fuga clean value=0 unfinished=1
(try _ :else 0)
```

```fuga clean value=2
(defop tief [(n Int)] -> Int (if (< n 1) 0 (+ 1 (tief (- n 1)))))
(try (tief 2) :else 0)
```

```fuga clean value=0
(let [x (at! [1 2] 5)] (try x :else 0))
```

```fuga finding=W-HINWEIS-31@1 value=5
(let [x 5] (try x :else 0))
```

Ein Parameter eines `defop` hat im Körper immer einen Wert, denn fehlt er, läuft der Körper nicht ([[FAIL-03]]). Das `try` steht hier an der falschen Stelle, und der Aufruf hat keinen Wert:

```fuga finding=W-HINWEIS-31@1 value=_
(defop sicher [(x Int)] -> Int (try x :else 0))
(sicher (at! [1 2] 5))
```

Ruft der Körper dagegen eine Funktion auf, die er bekommt, kann die scheitern:

```fuga clean value=0
(defop sicher [(f (Fn [Int] Int))] -> Int (try (f 5) :else 0))
(sicher (fn [i] (at! [1 2] i)))
```

Ein Port und ein Control haben schon vor der ersten Nachricht einen Wert, ein `Stored` vor dem ersten Speichern ([[FAIL-37]]). Kann der scheitern, gibt es etwas zu fangen, auch dort, wo der Port in einer anderen Island gelesen wird:

```fuga finding=W-HINWEIS-30@1 value=0.0
(Control c :default (at! [0.8] 3))
(try (control c) :else 0.0)
```

```fuga finding=W-HINWEIS-30@2 value=0,7,5
(defisland a :tick 60
  :in [(n Int :from main :init (at! [1] 3))] :out [(m Int :init 0)]
  (send (try n :else 7) -> m))
(send 5 -> n)
(port a m)
```

```fuga finding=W-HINWEIS-30@1 value=7
(Stored s :type Int :else (at! [1] 3) :file "a.json")
(try (stored s) :else 7)
```

```fuga finding=W-HINWEIS-30@1 value=0.0,1.0
(defisland a :tick 60 :out [(q Float :init (at! [1.0] 3))] (send 1.0 -> q))
(try (port a q) :else 0.0)
```

Gilt an der Stelle ein eigenes `:init`, braucht sie den Wert des Ports nicht:

```fuga finding=W-HINWEIS-30@1,W-HINWEIS-31@2 value=0.25
(Control c :default (at! [0.8] 3))
(try (control c :init 0.25) :else 0.0)
```

Er sagt, was von beiden es ist:

```pycon
>>> [f.text for p in ('(try 3 :else 0)', '(catch 3)') for f in nothing_to_catch(gather(read(p)))]
['in diesem try kann nichts scheitern', 'in diesem catch kann nichts scheitern']
```

Ein Vorgabewert zählt nur, wo der Aufruf ihn braucht ([[FAIL-34]]):

```fuga finding=W-HINWEIS-31@3 value=[3|3]
(defop f [:x (x Int :default (at! [1] 1)) :z (z Int :default 0)] -> Int (+ x z))
[(try (f :z 3) :else 3)
 (try (f :x 3) :else 0)]
```

Unter einem anderen Namen kann der Operator dasselbe:

```fuga finding=W-HINWEIS-31@3 value=1
(defop f [(a Int) :z (z Int :default 0)] -> Int (+ a z))
(let [g f]
  (try (g 1) :else 0))
```

## Modell

```python
def tries(facts):
    """(the try as it was written, its catch, is it one with :hold) for each try the reader wrote out (FAIL-22, FAIL-23)."""
    for m in facts.notes.get('matches', []):
        if text_of(m.items[2].items[1]).endswith(CAUGHT):
            b = let_binding(m.path, facts)
            held = b is not None and b.name.endswith(CAUGHT)
            yield tree_at(facts, b.place) if held else m, m.items[1], held


def first_values(facts):
    """(the place that reads, the expression whose value it gives before the first message) for each name under an :in, each
    port, control and stored: its own :init, else that of the port or the :default of the Control, or the :else of the Stored."""
    notes, heads = facts.notes, island_heads(facts.top)

    def said(node, count, word):
        return next((value for key, value in read_parts(node, count)[1] if key.text == word), None)

    reads = [(n.path, n.items[1].text, n.items[2].text, said(n, 2, ':init')) for n in notes.get('port-reads', [])]
    reads += [(n.path, 'show', n.items[1].text, said(n, 1, ':init')) for n in notes.get('control-reads', [])]
    reads += [(u.path, *input_source(heads, None, e)[:2], e.get(':init')) for b, e in notes.get('inputs', []) for u in facts.uses if u.binding is b]
    out = [(place, init or (entry := output_of(heads, island, port)) and entry.get(':init')) for place, island, port, init in reads]
    return out + [(n.path, said(d, 1, ':else')) for n in notes.get('stored-reads', []) for d in notes.get('stored', []) if d.items[1].text == n.items[1].text]


def may_lack(e, facts):
    """Is there something in this expression, or behind a name in it, whose value can lack?"""
    lacking = [n.path for n in facts.notes.get('forms', []) if n.items[0].text == 'raise' or n.items[0].text.endswith('!')
               or any(text_of(a) == ':blend' and not is_keyword(b) for a, b in zip(n.items, n.items[1:]))]               # DRAW-96
    lacking += [n.path for n in facts.notes.get('holes', []) + loose_sizes(facts)] + [*facts.notes.get('missing-cases', {}), *facts.notes.get('apart', {})]
    leads, first = [(u, p) for u in facts.uses for p in computed_at(u, facts)], first_values(facts)
    parts = [e.path]
    for p in parts:                                       # it grows
        here = lambda q: lies_in(q, p) and (p == e.path or not caught(q, p, facts))
        if any(map(here, lacking)) or any(here(u.path) and lies_in(u.path, part) for u, part in leads):
            return True
        parts += [start.path for place, start in first if start is not None and here(place) and start.path not in parts]
        for u in facts.uses:
            if here(u.path) and u.binding is not None and not u.in_prev:
                forms = [part for v, part in leads if v is u]
                if bound_by_let(u.binding, facts):
                    forms = [u.binding.place + (1, 2 * u.binding.index + 1)]
                elif not forms and any(u is c for c in facts.notes.get('called', [])) and u.binding.index is not None:
                    return True                           # what a parameter calls, only its call says
                parts += [f for f in forms if f not in parts]
    return False


@rule('FAIL-38')
def nothing_to_catch(facts):
    by_try = {c.path for t, c, held in tries(facts)}
    for c in facts.notes.get('catches', []):
        if not may_lack(c.items[1], facts):
            yield Finding('W-HINWEIS-31', c.line, f'in diesem {"try" if c.path in by_try else "catch"} kann nichts scheitern')
```
