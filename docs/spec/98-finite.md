---
type: chapter
title: "NaN und Unendlich"
status: draft
date: 2026-12-24
needs:
  - "[[20-expressions]]"
  - "[[40-state]]"
  - "[[48-for-each]]"
  - "[[54-types]]"
  - "[[56-records]]"
  - "[[60-islands]]"
  - "[[61-ports]]"
  - "[[64-collections]]"
  - "[[65-stored]]"
  - "[[66-gpu]]"
  - "[[67-rasters]]"
  - "[[69-swap]]"
  - "[[70-modules]]"
  - "[[72-sources]]"
  - "[[73-library]]"
  - "[[77-draw]]"
  - "[[81-animation]]"
  - "[[83-state-operators]]"
  - "[[86-devices]]"
  - "[[89-native]]"
  - "[[91-sequences]]"
  - "[[93-library-over-rasters]]"
  - "[[95-timeline]]"
---
# NaN und Unendlich

Eine Rechnung mit `Float` kann etwas ergeben, das keine endliche Zahl ist: Unendlich, minus Unendlich oder NaN. Im Tick sind das gewöhnliche Werte ([[NUM-22]]), und nichts scheitert an ihnen ([[NUM-23]]). In keiner Zelle bleiben sie stehen: Ein Texel, der in einem Bild kaputt ist, behält seine alte Farbe, und im nächsten Bild geht es von dort weiter. So hat es Johannes am 2. Dezember 2026 entschieden (`ne-abschluss.md` 6.5); die Sätze stehen in [[ADR-0162]].

Dieses Kapitel sagt, wie ein Programm nach solchen Zahlen fragt, was eine Zelle von ihnen annimmt und was sie dann gibt, und was das Zeichnen mit ihnen macht. Was die Rechenzeichen und die Funktionen geben, steht bei ihnen: [[NUM-22]], [[MATH-52]], [[LIB-60]], [[RASTER-94]], [[LIB-62]], [[COLL-77]]. Was Operatoren mit Zustand aufheben, sagen [[STATE-42]] bis [[STATE-47]], was ein Port annimmt [[PORT-53]] bis [[PORT-55]], und wie man den Schutz abschaltet [[ISLAND-43]].

## Fragen

![[FINITE-01]]

![[FINITE-02]]

![[FINITE-03]]

![[FINITE-04]]

![[FINITE-26]]

## Was eine Zelle annimmt

Eine Zelle ist, was etwas in den nächsten Tick trägt: ein Name, auf den ein `prev` zurückblickt, das `prev` selbst, wo es keinen Namen liest, ein `every-when`, ein `readback`, ein Name in einem Ablauf, der Zustand eines `states` und was ein Operator mit Zustand sich merkt.

![[FINITE-05]]

![[FINITE-06]]

![[FINITE-07]]

![[FINITE-08]]

![[FINITE-09]]

![[FINITE-10]]

![[NR-254]]

![[FINITE-11]]

## Was noch nie endlich war

![[FINITE-12]]

![[FINITE-13]]

![[FINITE-14]]

![[FINITE-15]]

![[FINITE-18]]

![[FINITE-19]]

![[FINITE-28]]

![[FINITE-27]]

## Was man im selben Tick sieht

![[FINITE-16]]

![[FINITE-17]]

## Was hinausgeht

Ein Wert-Port nimmt an wie eine Zelle ([[PORT-53]], [[PORT-54]]), ein Event-Port ein Event ganz oder gar nicht ([[PORT-55]]).

```python
def sent_on(turn, port, entry, value):
    """What goes out to this port, an output of the island or an input that show writes to, for the value it sends; None for nothing."""
    if is_finite(value):
        return value
    if is_events(entry):
        return None
    last, start = turn.islands.went.get((turn.name, port)), entry.get(':init')
    begin = None if start is None else tried(init_of, start, turn, types_of(turn.islands.trees))
    begin = None if isinstance(begin, NoValue) else begin  # an :init without a value gives no part
    taken, known = cell_takes(value, last), begin if last is None else last
    goes = neutral_rest(filled_from(taken, begin))
    nothing_new = isinstance(taken, Unheld) if known is None else goes == known
    return None if nothing_new and not any(is_finite(part) for part in singles(value)) else goes


GUARD['sent'] = sent_on
```

## Zeichnen

![[FINITE-20]]

![[FINITE-21]]

![[FINITE-22]]

![[FINITE-23]]

![[FINITE-24]]

![[FINITE-25]]

## Was einen Tick überdauert

Nach jedem Tick ist endlich, was in den Zellen steht ([[ZS-32]]). `held_over` gibt dafür jede Zahl, jeden Vektor und jede Farbe, die in ihnen stehen, ohne das, was noch nie da war, und ohne den Wert, mit dem `changed?` und `debounce` nur vergleichen ([[STATE-43]]). Einen Vektor nimmt eine Zelle ganz oder gar nicht ([[FINITE-06]]), eine Liste Element für Element, das `True` steht für `(entered?)`, ein `xfade` mit `:time` hält je Fall den Wert und sein Gewicht ([[FADE-29]]), und ein `states` hält den Zustand, die Events, die warten, und die Zustände davor ([[FINITE-27]], [[FINITE-28]]):

```pycon
>>> trees = read('(let [x (vec2 (/ 1.0 0.0) 2.0) xs [3.0 (/ 0.0 0.0)] a (prev x x) b (prev xs xs)] 1)')
>>> list(held_over(trees, tick(trees, {})[1]))
[3.0, True]
>>> trees = read('(defenum L (A Float) (B)) (xfade (A 2.0) :time 1.0 ((A c) c) ((B) 0.0))')
>>> tick(trees, {})[1][(1,), ':time']
{'A': (Case(name='A', payload=(2.0,)), 1.0)}
>>> list(held_over(trees, {((1,), ':time'): {'A': (Case('A', (math.nan,)), 0.5), 'B': (Case('B', ()), 0.5)}}))
[nan, 0.5, 0.5]
>>> trees = read('(let [x 1.0] (prev x 1.0))')
>>> list(held_over(trees, {((0,), 'x'): Raster((2,), (0.5, math.nan))}))
[0.5, nan]
>>> trees = read('(delay 1.0 2)')
>>> tick(trees, {})[1]
{((0,), '(state)'): ((1.0, Duration(units=0)),)}
>>> list(held_over(trees, tick(trees, {})[1]))
[1.0, Duration(units=0)]
>>> trees = read('(every-when true (debounce (/ 0.0 0.0) 0.1))')
>>> tick(trees, {})[1]
{((0,), 'dt'): 0, ((), ('(entered?)', (0,))): (), ((0, 2), '(state)'): (nan, Duration(units=0), Unheld(neutral=0.0)), ((0,), None): Unheld(neutral=0.0)}
>>> list(held_over(trees, tick(trees, {})[1]))
[0, Duration(units=0)]
>>> trees = read('(defenum L (A Float)) (states (A 1.0) ((A _) (to (A 2.0) :when false)))')
>>> held = tick(trees, {})[1][(1,), '(states)']
>>> held
Holds(state=Case(name='A', payload=(1.0,)), time=0, waiting=(), past=((Case(name='A', payload=(1.0,)), 0),))
>>> list(held_over(trees, {((1,), '(states)'): replace(held, state=Case('A', (math.nan,)), waiting=(math.inf,))}))
[nan, inf, 1.0, 0]
```

```python
def is_cell(cell, trees):
    """Whether something looks back at it: beside the cells the model keeps each name no prev reads."""
    place, name = site(cell), cell[1]
    return place in names_held(trees).get((LOOKED_BACK, name), ()) or not any(
        (b.place, b.name) == (place, name) for b in facts_of(trees).bindings)


def one_by_one(held):
    """What a cell holds, one value after the other: an operator keeps several, side by side or by their cases (FADE-29)."""
    if type(held) in KEEPERS:
        held = KEEPERS[type(held)][0](held)
    if type(held) in (tuple, dict):
        for part in held.values() if type(held) is dict else held:
            yield from one_by_one(part)
    elif held is not None:
        yield from singles(held)


def only_compared(cell, held, trees):
    """What a cell holds, in two: the values changed? and debounce only compare with (STATE-43), and the others."""
    if cell[1] != STATE:
        return (), held
    place = site(cell)
    call = functools.reduce(lambda node, i: node.items[i], place[1:], trees[place[0]])
    if not (is_form(call, 'changed?') or is_form(call, 'debounce')):
        return (), held
    first, *rest = held
    return (first,), tuple(rest)


def held_over(trees, cells):
    """The values that the cells of main hold for the next tick, one after the other."""
    for cell, held in cells.items():
        if is_cell(cell, trees):
            compared, others = only_compared(cell, held, trees)
            yield from (v for v in one_by_one(others) if not isinstance(v, Unheld))


GUARD['held_over'] = held_over
```

Nach einem Swap rechnet eine Island mit Schutz nur mit Zellen weiter, die auch er gelassen hätte ([[SWAP-68]]):

```python
def never_taken(held):
    """What a cell holds, where a part that is not finite was never taken."""
    if type(held) in KEEPERS:
        return KEEPERS[type(held)][1](held, lambda value: from_cell(never_taken(value)), is_finite)
    if type(held) is dict:
        return {case: never_taken(part) for case, part in held.items()}
    return tuple(never_taken(part) for part in held) if type(held) is tuple else cell_takes(held, None)


def held_swapped(cell, held, head, trees):
    """With what this cell of the island with this head goes on after a swap."""
    if not has_guard(head):
        return held
    compared, others = only_compared(cell, held, trees)
    return compared + never_taken(others) if compared else never_taken(others)


GUARD['swapped'] = held_swapped
```

Was dieses Kapitel den kleinen Programmen des Treibers beisteuert, nur bis vier Knoten, denn jedes Blatt vervielfacht ihre Zahl ([[ADR-0061]]):

```small 4
(/ 1.0 0.0)
(/ 0.0 0.0)
(finite? {})
(finite {} {})
```
