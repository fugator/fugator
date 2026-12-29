---
type: rule
id: SWAP-56
title: "Eingänge eines Aufrufs, durch den nur eine Stelle geht"
status: decided
decisions:
  - "[[ADR-0144]]"
---
# SWAP-56 Eingänge eines Aufrufs, durch den nur eine Stelle geht

> Geht nur eine der beiden Stellen durch einen Aufruf, gehört zu jedem Eingang dieses Aufrufs, dessen Argument ein Name ist, die Zelle dieses Namens: Der Eingang der neuen Fassung beginnt mit ihrem Wert, und der Wert eines Eingangs der alten geht an sie über.

Satz 19 ([[ADR-0144]]). Beim Gruppieren wird aus dem Draht, den ein Node liest, ein Eingang der neuen Definition. `tempo` sieht mit `prev` nach, wo `ort` im letzten Tick war; nach dem Gruppieren schaut dieses `prev` auf den Eingang. Er beginnt mit dem Wert von `ort`, und `tempo` bleibt 5; begänne er von vorn, spränge es in Tick 3 auf 15:

```fuga clean value=[5|5],[10|5],[115|5],[120|5]
(let [ort (+ (prev ort 0) 5)
      tempo (- ort (prev ort 0))]
  [ort tempo])
;; === swap 2
(Moved [main tempo] [main tempo g tempo])
(defop g [(ort Int)] -> Int
  (let [tempo (- ort (prev ort 0))] tempo))
(let [ort (+ (prev ort 0) 5)
      tempo (g ort)]
  [(+ 100 ort) tempo])
```

Was sonst neben `ort` steht und mit dem Swap wegfällt, hier ein `if`, ändert daran nichts:

```fuga clean value=[5|5|1],[10|5|2],[115|5|0],[120|5|0]
(let [ort (+ (prev ort 0) 5)
      hell (if (< ort 10) 1 2)
      tempo (- ort (prev ort 0))]
  [ort tempo hell])
;; === swap 2
(Moved [main tempo] [main tempo g tempo])
(defop g [(ort Int)] -> Int
  (let [tempo (- ort (prev ort 0))] tempo))
(let [ort (+ (prev ort 0) 5)
      tempo (g ort)]
  [(+ 100 ort) tempo 0])
```

Der Weg zurück, wenn der Editor `g` auflöst:

```fuga clean value=[5|5],[10|5],[115|5],[120|5]
(defop g [(ort Int)] -> Int
  (let [tempo (- ort (prev ort 0))] tempo))
(let [ort (+ (prev ort 0) 5)
      tempo (g ort)]
  [ort tempo])
;; === swap 2
(Moved [main tempo g tempo] [main tempo])
(let [ort (+ (prev ort 0) 5)
      tempo (- ort (prev ort 0))]
  [(+ 100 ort) tempo])
```

Durch den Aufruf von `f` geht hier nur die alte Stelle, durch den von `g` nur die neue. Der Satz gilt für jeden der beiden: Der Wert des Eingangs von `f` geht an `ort`, und der von `g` beginnt mit ihm:

```fuga clean value=[5|5],[10|5],[115|5],[120|5]
(defop f [(ort Int)] -> Int
  (let [tempo (- ort (prev ort 0))] tempo))
(let [ort (+ (prev ort 0) 5)
      a (f ort)]
  [ort a])
;; === swap 2
(Moved [main a f tempo] [main b g schnell])
(defop g [(wo Int)] -> Int
  (let [schnell (- wo (prev wo 0))] schnell))
(let [ort (+ (prev ort 0) 5)
      b (g ort)]
  [(+ 100 ort) b])
```

Der Eingang kann anders heißen als der Draht. Sieht draußen niemand mehr zurück, hat `ort` dort keine Zelle mehr, und die im Eingang nimmt ihren Platz ein; verloren geht nichts:

```fuga clean value=5,5,105,105
(let [t (+ (prev t 0) 1)
      ort (* 5 t)
      tempo (- ort (prev ort 0))]
  tempo)
;; === swap 2
(Moved [main tempo] [main tempo g tempo])
(defop g [(weg Int)] -> Int
  (let [tempo (- weg (prev weg 0))] tempo))
(let [t (+ (prev t 0) 1)
      ort (* 5 t)
      tempo (g ort)]
  (+ 100 tempo))
```

```fuga clean value=5,5,105,105
(defop g [(weg Int)] -> Int
  (let [tempo (- weg (prev weg 0))] tempo))
(let [t (+ (prev t 0) 1)
      ort (* 5 t)
      tempo (g ort)]
  tempo)
;; === swap 2
(Moved [main tempo g tempo] [main tempo])
(let [t (+ (prev t 0) 1)
      ort (* 5 t)
      tempo (- ort (prev ort 0))]
  (+ 100 tempo))
```

Auch ein Eingang mit Schlüsselwort, und auch, wenn der Draht im selben Swap umbenannt oder selbst gruppiert wird:

```fuga clean value=5,5,105,105
(let [t (+ (prev t 0) 1)
      ort (* 5 t)
      tempo (- ort (prev ort 0))]
  tempo)
;; === swap 2
(Moved [main tempo] [main v g tempo])
(Moved [main ort] [main strecke])
(defop g [:weg (weg Int :default 3)] -> Int
  (let [tempo (- weg (prev weg 0))] tempo))
(let [t (+ (prev t 0) 1)
      strecke (* 5 t)
      v (g :weg strecke)]
  (+ 100 v))
```

```fuga clean value=5,5,105,105
(let [ort (+ (prev ort 0) 5)
      tempo (- ort (prev ort 0))]
  tempo)
;; === swap 2
(Moved [main tempo] [main tempo g tempo])
(Moved [main ort] [main ort fahrt x])
(defop fahrt [] -> Int (let [x (+ (prev x 0) 5)] x))
(defop g [(weg Int)] -> Int
  (let [tempo (- weg (prev weg 0))] tempo))
(let [ort (fahrt)
      tempo (g ort)]
  (+ 100 tempo))
```

Bekommt im selben Swap etwas einen neuen Namen, das in dem Gruppierten steht, braucht es einen eigenen Zuordnungshinweis ([[SWAP-37]]); der Eingang bekommt seinen Wert auch dann, in welcher Reihenfolge die beiden auch dastehen:

```fuga clean value=3,6,106,106
(let [t (+ (prev t 0) 1)
      b (* 3 (let [y (- t (prev t 0))] (+ y (prev y 0))))]
  b)
;; === swap 2
(Moved [main b] [main b g b])
(Moved [main b y] [main b g b z])
(defop g [(t Int)] -> Int
  (let [b (* 3 (let [z (- t (prev t 0))] (+ z (prev z 0))))] b))
(let [t (+ (prev t 0) 1) b (g t)] (+ 100 b))
```

Ein Eingang, auf den kein `prev` schaut, ist keine Zelle und bekommt nichts:

```fuga clean value=10,20,3.0,3.0
(let [ort (+ (prev ort 0) 5)
      tempo (* 2 ort)]
  tempo)
;; === swap 2 confirm
(Moved [main tempo] [main tempo g tempo])
(defop g [(ort Float)] -> Float
  (let [tempo (* 2.0 ort)] tempo))
(let [ort 1.5
      tempo (g ort)]
  tempo)
```

Schaut eines auf ihn, müssen beide denselben Typ haben ([[SWAP-11]]). `ort` war ein `Int`, und der Eingang ist ein `Float`:

```fuga clean open=shapes ticks=4
(let [ort (+ (prev ort 0) 5)
      tempo (- ort (prev ort 0))]
  [tempo])
;; === swap 2
(Moved [main tempo] [main tempo g tempo])
(defop g [(ort Float)] -> Float
  (let [tempo (- ort (prev ort 0.0))] tempo))
(let [ort 1.5
      tempo (g ort)]
  [tempo])
```

Gibt ein Aufruf den Eingang weiter, zählt der Name ganz außen:

```fuga clean value=5,5,105,105
(let [t (+ (prev t 0) 1)
      ort (* 5 t)
      tempo (- ort (prev ort 0))]
  tempo)
;; === swap 2
(Moved [main tempo] [main tempo g h tempo])
(defop h [(w Int)] -> Int
  (let [tempo (- w (prev w 0))] tempo))
(defop g [(v Int)] -> Int (h v))
(let [t (+ (prev t 0) 1)
      ort (* 5 t)
      tempo (g ort)]
  (+ 100 tempo))
```

Heißen mehrere Drähte so, zählt ihre Reihenfolge im Text:

```fuga clean value=[2|20],[2|20],[102|20],[102|20]
(let [t (+ (prev t 0) 1)]
  [(let [x (* 2 t) y (- x (prev x 0))] y)
   (let [x (* 20 t) z (- x (prev x 0))] z)])
;; === swap 2
(Moved [main y] [main y g y])
(Moved [main z] [main z g y])
(defop g [(x Int)] -> Int (let [y (- x (prev x 0))] y))
(let [t (+ (prev t 0) 1)]
  [(let [x (* 2 t) y (g x)] (+ 100 y))
   (let [x (* 20 t) z (g x)] z)])
```

Sonst sagt es ihre Stelle. Der Draht `ort` in `x` ist nicht der außen:

```fuga clean value=[5|2],[5|2],[105|2],[105|2]
(let [t (+ (prev t 0) 1)
      ort (* 5 t)
      x (let [ort (* 2 t) tempo (- ort (prev ort 0))] tempo)]
  [(- ort (prev ort 0)) x])
;; === swap 2
(Moved [main x tempo] [main x g tempo])
(defop g [(ort Int)] -> Int
  (let [tempo (- ort (prev ort 0))] tempo))
(let [t (+ (prev t 0) 1)
      ort (* 5 t)
      x (let [ort (* 2 t) tempo (g ort)] tempo)]
  [(+ 100 (- ort (prev ort 0))) x])
```

In einem `defop` kann der Name selbst ein Eingang sein:

```fuga clean value=5,5,105,105
(defop z [(ort Int)] -> Int
  (let [tempo (- ort (prev ort 0))] tempo))
(let [t (+ (prev t 0) 1)] (z (* 5 t)))
;; === swap 2
(Moved [z tempo] [z tempo g tempo])
(defop g [(weg Int)] -> Int
  (let [tempo (- weg (prev weg 0))] tempo))
(defop z [(ort Int)] -> Int
  (let [tempo (g ort)] tempo))
(let [t (+ (prev t 0) 1)] (+ 100 (z (* 5 t))))
```

In einem Element ist es ein Draht des Elements, sein eigener Name oder ein Draht von draußen. Der von draußen hat danach in jedem Element eine Zelle:

```fuga clean value=[5|7],[5|7],[105|107],[105|107]
(let [t (+ (prev t 0) 1)]
  (for-each [x [5 7]]
    (let [ort (* x t)
          tempo (- ort (prev ort 0))]
      tempo)))
;; === swap 2
(Moved [main for-each tempo] [main for-each tempo g tempo])
(defop g [(weg Int)] -> Int
  (let [tempo (- weg (prev weg 0))] tempo))
(let [t (+ (prev t 0) 1)]
  (for-each [x [5 7]]
    (let [ort (* x t)
          tempo (g ort)]
      (+ 100 tempo))))
```

```fuga clean value=[1|10],[1|10],[101|110],[1001|1010]
(let [t (+ (prev t 0) 1)]
  (for-each [x [t (* 10 t)]]
    (let [d (- x (prev x 0))] d)))
;; === swap 2
(Moved [main for-each d] [main for-each d g d])
(defop g [(v Int)] -> Int (let [d (- v (prev v 0))] d))
(let [t (+ (prev t 0) 1)]
  (for-each [x [t (* 10 t)]]
    (let [d (g x)] (+ 100 d))))
;; === swap 3
(Moved [main for-each d g d] [main for-each d])
(let [t (+ (prev t 0) 1)]
  (for-each [x [t (* 10 t)]]
    (let [d (- x (prev x 0))] (+ 1000 d))))
```

```fuga clean value=[1|1],[1|1],[101|101],[1001|1001]
(let [t (* 1 (+ (prev n 0) 1)) n t]
  (for-each [x [5 7]]
    (let [d (- t (prev t 0))] d)))
;; === swap 2
(Moved [main for-each d] [main for-each d g d])
(defop g [(v Int)] -> Int (let [d (- v (prev v 0))] d))
(let [t (* 1 (+ (prev n 0) 1)) n t]
  (for-each [x [5 7]]
    (let [d (g t)] (+ 100 d))))
;; === swap 3
(Moved [main for-each d g d] [main for-each d])
(let [t (* 1 (+ (prev n 0) 1)) n t]
  (for-each [x [5 7]]
    (let [d (- t (prev t 0))] (+ 1000 d))))
```

Hat das `for-each` beim Swap kein Element, gibt es den Eingang noch nirgends, der die Zelle von `ort` übernähme. Sie ist verloren, und der Swap wird abgelehnt ([[SWAP-14]]):

```fuga finding=W-HINWEIS-01@2 value=[],[],[],[6|7],[6|7] ticks=5
(let [t (+ (prev t 0) 1) ort (* 5 t) ps (if (< t 4) [] [1 2])]
  (for-each [p ps :key p] (let [tempo (- ort (prev ort 0))] (+ p tempo))))
;; === swap 2
(Moved [main for-each tempo] [main for-each tempo g tempo])
(defop g [(ort Int)] -> Int (let [tempo (- ort (prev ort 0))] tempo))
(let [t (+ (prev t 0) 1) ort (* 5 t) ps (if (< t 4) [] [1 2])]
  (for-each [p ps :key p] (let [tempo (g ort)] (+ 100 (+ p tempo)))))
```

Beim Auflösen ist es umgekehrt: Die Eingänge aller Elemente gehen an den einen Draht über. Haben sie alle im letzten Tick gerechnet, halten sie denselben Wert, seinen; halten sie verschiedene, gilt der zuletzt gerechnete ([[SWAP-67]]):

```fuga clean value=[2|2],[2|2],[2|2],[2|2],[2|2],[2|2] ticks=6
(defop g [(p Int)] -> Int (let [d (- p (prev p 0))] d))
(let [t (+ (prev t 0) 1) a (* 2 t)]
  (for-each [x [1 2]] (if (< x 3) (g a) 0)))
;; === swap 4
(Moved [main for-each (then) g d] [main for-each (then) d])
(let [t (+ (prev t 0) 1) a (* 2 t)]
  (for-each [x [1 2]] (if (< x 3) (let [d (- a (prev a 0))] d) 0)))
```

Ist das Argument kein Name, hat der Eingang keine Zelle, der er entspräche. Hier ist `ort` weg, seine Zelle verloren, und der Swap abgelehnt:

```fuga clean value=5,5,5,5
(let [t (+ (prev t 0) 1)
      ort (* 5 t)
      tempo (- ort (prev ort 0))]
  tempo)
;; === swap 2
(Moved [main tempo] [main tempo g tempo])
(defop g [(weg Int)] -> Int
  (let [tempo (- weg (prev weg 0))] tempo))
(let [t (+ (prev t 0) 1)
      tempo (g (* 5 t))]
  (+ 100 tempo))
```

Nennt ein eigener Zuordnungshinweis den Eingang, behält er seinen Wert auch dann:

```fuga clean value=2,6,110,114
(defop z [(x Int)] -> Int
  (let [d (+ x (prev x 0))] d))
(let [t (+ (prev t 0) 1)
      p (z (* 2 t))]
  p)
;; === swap 2
(Moved [main p z x] [main x])
(Moved [main p z d] [main p])
(defop z [(x Int)] -> Int
  (let [d (+ x (prev x 0))] d))
(let [t (+ (prev t 0) 1)
      x (* 2 t)
      p (+ x (prev x 0))]
  (+ 100 p))
```

Ein Aufruf, durch den beide Stellen gehen, ist der Fall nicht; seine Eingänge findet der Swap wie jede Zelle ([[SWAP-04]], [[SWAP-08]]). Und ohne Zuordnungshinweis beginnt der Eingang eines neuen Aufrufs von vorn wie jede neue Zelle:

```fuga clean value=5,5,115,105
(let [t (+ (prev t 0) 1)
      ort (* 5 t)
      tempo (- ort (prev ort 0))]
  tempo)
;; === swap 2 confirm
(defop g [(weg Int)] -> Int
  (let [tempo (- weg (prev weg 0))] tempo))
(let [t (+ (prev t 0) 1)
      ort (* 5 t)
      tempo (g ort)]
  (+ 100 tempo))
```

## Modell

`wire` gibt den Namen, der an einer Stelle des Laufs steht, `wire_outside` den Namen draußen, für den ein Eingang steht, über jeden der Aufrufe hinweg. `crossings` sammelt die Aufrufe, durch die nur eine der beiden Stellen geht, und `handed_over` die Zellen, die einander entsprechen.

```python
def wire(place, side):
    """The cell of the name that stands at this place of the run, whether or not it holds one; None where no name of a
    binding stands there."""
    node = side.nodes[site((place, None))]
    b = binding_at(node, side) if is_name(node) else None
    return name_in_run(b, place, side) if b and b.name == node.text else None


def name_in_run(b, place, side):
    """The cell of a name that is used at this place of the run."""
    around = place_beside(place, ())
    while around and isinstance(around[-2], tuple):      # in an element: its own name, or one bound in it or outside
        loop = written(around[:-2])
        if b.place == loop:
            return around[:-1], b.name
        if lies_in(b.place, loop):
            break
        around = around[:len(around) - 2 - len(loop)]
    return around + cell_place(b, side.facts), b.name


def wire_outside(cell, side, calls):
    """The cell of the name that an input of one of these calls gets its value from, over each of them; None where an argument
    is no name."""
    defops = defops_at(side.facts)
    while cell and any(cell[0] == call + (AT,) + defops[written(call)].path for call in calls):
        call = cell[0][:-2]
        b = next(b for b in side.facts.bindings if (b.place, b.name) == (site(cell), cell[1]))
        (given,) = arguments_of(b, side, written(call)) or (None,)
        cell = given and lies_in(given.path, written(call)) and wire(place_beside(call, given.path), side)
    return cell or None


def crossings(state, top):
    """Of each hint, wherever it holds in the run, the calls that only its Stelle in A goes through, and only the one in B."""
    out = []
    for place, name in state:
        for body in bodies_around(place):
            f = frame(body, top)
            for move in f[0].hints.here if f else ():
                on = along_way(move.old.way, place[len(body):])
                if on:
                    old, new = ({start + place_behind(way[:i], on[0]) + at: defops_at(side.facts)[at].items[1].text
                                 for i, (at, key) in enumerate(way) if key == AT}
                                for side, start, way in ((top.a, body, move.old.way), (top.b, f[1], move.new.way)))
                    old, new = ({call: top.hints.called(name, side) or name for call, name in calls.items()} for side, calls in enumerate((old, new)))
                    out.append((tuple(c for c in old if old[c] not in new.values()), tuple(c for c in new if new[c] not in old.values())))
    return dict.fromkeys(out)


def handed_over(state, top):
    """The cells of A and of B that belong together as an input of such a call and the name outside that is its argument."""
    def homes(cell):
        """The names in B that are this one of A."""
        around, there = holds_value(cell, top)
        own = None if around else own_place(cell, top) or own_place(cell, top, wire=True)
        return list(there) if around else [own] * bool(own)

    out = []
    for gone, come in crossings(state, top):
        inputs = [((call + (AT,) + b.place, b.name), side, calls) for side, calls in ((top.a, gone), (top.b, come)) for call in calls
                  for b in side.facts.bindings if b.place == defops_at(side.facts)[written(call)].path and keeps_value((b.place, b.name), side)]
        for cell, side, calls in inputs:
            name = wire_outside(cell, side, calls)
            if name and side is top.b:
                out += [(c, cell) for c in state if name in homes(c)]
            elif name and cell in state:
                out += [(cell, there) for there in homes(name) if keeps_value(there, top.b)]
    return [(cell, there) for cell, there in out if takes_over(cell, there, top, state)]
```
