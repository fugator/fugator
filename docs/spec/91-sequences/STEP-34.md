---
type: rule
id: STEP-34
title: "Der laufende Schritt beim Swap"
status: decided
decisions:
  - "[[ADR-0134]]"
---
# STEP-34 Der laufende Schritt beim Swap

> Ein Swap paart die Warteschritte eines Ablaufs, jeden höchstens einmal: zuerst über gleiche Namen, dann über gleichen umgeschriebenen Text, der in beiden Fassungen einmal vorkommt, dann den laufenden mit dem an seiner Stelle, wenn vor ihm in beiden Fassungen dasselbe steht; ohne Partner ist die Stelle des laufenden ein Verlust.

S34 des Pakets ([[ADR-0134]], R6), aus E16 Regel 8. Eine Ampel steht bei 2, dem zweiten Schritt. Ganz vorn kommt ein Schritt dazu; die Ampel bleibt bei 2, mit ihrer Restzeit, denn der Text von 2 steht in beiden Fassungen einmal:

```fuga clean value=1,1,1,2,2,2,7,7,7,1,1,1,2
(sequence
  (repeat
    (stay 1 :for 0.05)
    (stay 2 :for 0.05)))
;; === swap 4
(sequence
  (repeat
    (stay 7 :for 0.05)
    (stay 1 :for 0.05)
    (stay 2 :for 0.05)))
```

Direkt vor dem laufenden Schritt ist es dasselbe; der neue Schritt kommt in der nächsten Runde:

```fuga clean value=1,1,1,2,2,2,1,1,1,7,7,7,2
(sequence
  (repeat
    (stay 1 :for 0.05)
    (stay 2 :for 0.05)))
;; === swap 4
(sequence
  (repeat
    (stay 1 :for 0.05)
    (stay 7 :for 0.05)
    (stay 2 :for 0.05)))
```

Ändert sich nur er, und vor ihm steht dasselbe, läuft er in der neuen Fassung weiter. Eine geänderte Dauer zählt ab seinem Beginn (Z6):

```fuga clean value=1,1,1,2,8,8,1
(sequence
  (repeat
    (stay 1 :for 0.05)
    (stay 2 :for 0.05)))
;; === swap 4
(sequence
  (repeat
    (stay 1 :for 0.05)
    (stay 8 :for 0.05)))
```

```fuga clean value=1,1,1,2,2,2,2,2,2,1
(sequence
  (repeat
    (stay 1 :for 0.05)
    (stay 2 :for 0.05)))
;; === swap 4
(sequence
  (repeat
    (stay 1 :for 0.05)
    (stay 2 :for 0.1)))
```

Löscht man ihn, ist die Stelle verloren, und der Swap braucht eine Bestätigung ([[SWAP-12]], [[SWAP-14]]); ohne sie läuft die alte Fassung weiter:

```fuga clean value=1,1,1,2,2,2,3,3,3,1
(sequence (repeat (stay 1 :for 0.05) (stay 2 :for 0.05) (stay 3 :for 0.05)))
;; === swap 4
(sequence (repeat (stay 1 :for 0.05) (stay 3 :for 0.05)))
```

```fuga clean value=1,1,1,2,1,1,1,3,3,3
(sequence (repeat (stay 1 :for 0.05) (stay 2 :for 0.05) (stay 3 :for 0.05)))
;; === swap 4 confirm
(sequence (repeat (stay 1 :for 0.05) (stay 3 :for 0.05)))
```

Ein Name geht vor dem Text und vor der Stelle:

```fuga clean value=1,1,1,2,8,8,1,1,1,2,2,2,8
(sequence (repeat (stay 1 :for 0.05) (stay 2 :for 0.05 :step b)))
;; === swap 4
(sequence (repeat (stay 1 :for 0.05) (stay 2 :for 0.05) (stay 8 :for 0.05 :step b)))
```

Ebenso, wo der Swap einen `defop` dieses Namens bringt; hinter `:step` steht kein Aufruf:

```fuga clean value=1,1,1,2,8,8,1,1,1
(module haupt)
(use fx)
(sequence (repeat (stay 1 :for 0.05) (stay 2 :for 0.05 :step b)))
;; ---
(module fx)
;; === swap 4
(module haupt)
(use fx)
(sequence (repeat (stay 1 :for 0.05) (stay 2 :for 0.05) (stay 8 :for 0.05 :step b)))
;; ---
(module fx)
(defop b [] -> Int 1)
```

Kommt sein Text zweimal vor, zählt nur die Stelle:

```fuga clean value=1,1,1,2,2,2,1,1,1,3
(sequence (repeat (stay 1 :for 0.05) (stay 2 :for 0.05) (stay 1 :for 0.05) (stay 3 :for 0.05)))
;; === swap 7
(sequence (repeat (stay 1 :for 0.05) (stay 2 :for 0.05) (stay 1 :for 0.05) (stay 3 :for 0.05)))
```

```fuga clean value=1,1,1,2,2,2,1,1,1,3,3,3,1,1,1,2
(sequence (repeat (stay 1 :for 0.05) (stay 2 :for 0.05) (stay 1 :for 0.05) (stay 3 :for 0.05)))
;; === swap 7
(sequence (repeat (stay 7 :for 0.05) (stay 1 :for 0.05) (stay 2 :for 0.05) (stay 1 :for 0.05) (stay 3 :for 0.05)))
```

Im letzten Beispiel steht vor ihm nicht mehr dasselbe, und die alte Fassung läuft weiter.

Zum Text gehört auch der Vorsatz eines Namens: `pi` ist hier ein eigener, `x/pi` einer der Bibliothek ([[MOD-21]]). Der laufende Schritt ist nach dem Swap der erste, und nach ihm kommt der mit `x/pi`:

```fuga clean value=3.1415927410125732,3.1415927410125732,3.1415927410125732,5.0,5.0,5.0,3.1415927410125732
(use core :as x)
(let [pi 5.0]
  (sequence (stay x/pi :for 0.05) (stay pi :for 0.05) (stay 0.0)))
;; === swap 4
(use core :as x)
(let [pi 5.0]
  (sequence (stay pi :for 0.05) (stay x/pi :for 0.05) (stay 0.0)))
```

Und hier steht vor dem laufenden Schritt nicht mehr dasselbe, und die alte Fassung läuft weiter:

```fuga clean value=5.0,5.0,5.0,1.0,1.0,1.0,2.0,2.0,2.0,1.0,1.0,1.0,5.0
(use core :as x)
(let [pi 5.0]
  (sequence (repeat (stay pi :for 0.05) (stay 1.0 :for 0.05) (stay 2.0 :for 0.05) (stay 1.0 :for 0.05))))
;; === swap 5
(use core :as x)
(let [pi 5.0]
  (sequence (repeat (stay x/pi :for 0.05) (stay 1.0 :for 0.05) (stay 2.0 :for 0.05) (stay 1.0 :for 0.05))))
```

Haben zwei Schritte denselben Namen, sind sie ein Paar, auch wenn aus dem Warten auf eine Zeit eines auf eine Bedingung wird:

```fuga clean effects=-,-,-,-,-,-,-,1->p,-
(let [n (+ (prev n -1) 1)]
  (sequence (wait 0.05) (wait 0.1 :step a) (send 1 -> p)))
;; === swap 5
(let [n (+ (prev n -1) 1)]
  (sequence (send 9 -> p) (wait 0.05) (wait-for (= n 7) :step a) (send 1 -> p)))
```

Fehlt in der neuen Fassung der ganze Ablauf, ist auch seine Stelle verloren; kommt er wieder, beginnt er von vorn:

```fuga clean value=0,0,0,1,7,7,0,0,0
(sequence (stay 0 :for 0.05) (stay 1))
;; === swap 4 confirm
7
;; === swap 6
(sequence (stay 0 :for 0.05) (stay 1))
```

## Modell

```python
APART['sequence'] = 1
OF_BRANCH.extend((STANDS, OWED, BEFORE, ENDED))
KEPT.append(lambda facts: {(place, name) for s, steps in sequences(facts) for place, name, e in held_names(steps)})


def steps_at(place, side):
    """The steps of the sequence written at this place (steps_in)."""
    return next(steps for s, steps in sequences(side.facts) if s.path == place)


def before_it(whole, step):
    """What stands before the step in this sequence: each bracket and leaf with its place in it, in the order of the text."""
    return [(n.path[len(whole.path):], n.open if isinstance(n, Seq) else as_code(n)) for n in nodes_in(whole) if n.path < step.path]


def keys_of_steps(place, side, read=lambda node: node):
    """Each step of the sequence at this place, and what a form asks, by its place: its name, its text and what stands
    before it, each of the last two beside what kind of step it is (STEP-42) and as `read` gives it."""
    whole, found = read(side.nodes[place]), {}
    for what, node in steps_at(place, side):
        q = node.path
        found.setdefault(q, (what == 'waits' and step_name(node) or None, (what, as_code(read(side.nodes[q]))), (what, before_it(whole, side.nodes[q]))))
    return found


def partners(old, new, p):
    """The partner in B of each step of a sequence of A that has one, by their places."""
    olds, news = keys_of_steps(old, p.a, p.reads(p.a)), keys_of_steps(new, p.b, p.reads(p.b))
    pairs = {q: r for q, (name, text, (what, before)) in olds.items() if what == 'unknown'
             for r, others in news.items() if others[2][1] == before}      # a hole with what fills it (STEP-56)
    for k in range(3):                                    # the name, then the text, then the place
        for q, keys in olds.items():
            alike = [r for r, others in news.items() if others[k] == keys[k]]
            once = [others[k] for others in olds.values()].count(keys[k]) == len(alike) == 1
            if keys[k] is not None and once and q not in pairs and alike[0] not in pairs.values():
                pairs[q] = alike[0]
    return pairs


def bodies(place, side):
    """The places of the steps the sequence at this place can stand in or before, but for the forms it goes through: each
    is a body of its own."""
    return [q for q, (name, (what, text), before) in keys_of_steps(place, side).items() if what in ('waits', 'lasts', 'asked', 'unknown', None)]


ENTERED.append(lambda node, side: any(node.path in bodies(s.path, side) for s, steps in sequences(side.facts)))    # STEP-37


def in_sequence(place, p):
    """The bodies for a place in a sequence: a step it can stand in and its partner, or the two sequences without such
    steps; None where it lies in no sequence, False where the swap finds none for it."""
    here = next((s for s in p.old.spots if head_of(s.node) == 'sequence' and place != s.node.path and lies_in(place, s.node.path)), None)
    if here is None:
        return None
    there = partner(here, PLACE, p)
    if not there:
        return False
    old, new = here.node.path, there.node.path
    step = next((q for q in bodies(old, p.a) if lies_in(place, q)), None)
    if step is None:
        return Pair(p.a, p.b, *[without_steps(side.nodes[q], bodies(q, side), side).items[1:] for q, side in ((old, p.a), (new, p.b))], hints=p.hints)
    found_there = partners(old, new, p).get(step)
    return found_there is not None and Pair(p.a, p.b, [p.a.nodes[step]], [p.b.nodes[found_there]], 'branch', hints=p.hints)


def without_steps(node, steps, side):
    """The sequence with a leaf in place of each of these steps; the leaf keeps its text."""
    if node.path in steps:
        return Atom(text_of(node), node.line, node.path)
    if isinstance(node, Seq):
        return Seq(node.open, tuple(without_steps(n, steps, side) for n in node.items), node.line, node.path)
    return node


INSIDE.append(in_sequence)
```
