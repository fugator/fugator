---
type: chapter
title: "Bibliothek, Teil 2: Operatoren mit Zustand"
status: draft
date: 2026-12-22
needs:
  - "[[40-state]]"
  - "[[44-every-when]]"
  - "[[46-entered]]"
  - "[[54-types]]"
  - "[[63-transitions]]"
  - "[[66-gpu]]"
  - "[[68-lag]]"
  - "[[69-swap]]"
  - "[[70-modules]]"
  - "[[71-incremental]]"
  - "[[73-library]]"
  - "[[74-time]]"
  - "[[77-draw]]"
---
# Bibliothek, Teil 2: Operatoren mit Zustand

Das Kapitel bringt aus dem Paket „Operatoren mit Zustand“ ([[ADR-0113]]), was sich etwas merkt: Kanten (`rising`, `falling`, `changed?`, `became?`, `added`, `removed`), die Zeit in einem Kontext (`first?`, `time-true`, `since-enter`), Glätten (`smooth`, `debounce`), Verlauf und Takt (`history`, `gather`, `pulse-rate`), dazu die Kurven `ease-in`, `ease-out` und `ease-in-out`, die sich nichts merken. `pulse-every` mit `:phase` steht in [[44-every-when]], `hold-when` und `(prev x start :reset c)` stehen in [[40-state]], `:max-dt` in [[60-islands]]. Aus der fünften Runde offener Fragen ([[ADR-0180]]) kommt `time-scaled` dazu, eine Zeit mit eigenem Tempo.

Jeder dieser Operatoren lässt sich in Fuga selbst schreiben, aus `prev`, `if`, `(entered?)` und `tick-dt`. Das Modell rechnet sie nicht als Text, sondern in einem Schritt je Aktivierung: aus dem, was seine Zelle hält, und den Werten der Argumente der Wert und was die Zelle danach hält. Die Zelle liegt am Ort des Aufrufs, wie die von `pulse-every` ([[EVERY-14]]); damit gilt für sie, was für jede Zelle gilt: Sie friert mit ihrem Kontext ein ([[PREV-03]]), ein Reset leert sie ([[RESET-02]]), und jedes Element eines `for-each` und jede Instanz eines Operators hat ihre eigene.

```python
STATE = '(state)'         # the name of the cell an operator of this chapter has at the place of its call; no program can bind it
HELD_TOO = {}             # head -> the place in its form whose type its cell holds beside that of its value


def held_type(node, side):
    """The types the cell of such an operator holds: that of its value, and that of what its value does not show."""
    return ' '.join(side.types[n.path] for n in [node, *(node.items[i] for i in HELD_TOO.get(node.items[0].text, ()))])


CELL_TYPES[STATE] = held_type


def activated(step, node, run, *values):
    """One activation of an operator with state. step(before, node, run, *values) gives its value and what its cell
    holds then, from what it held: None at the first activation and after a reset."""
    cell = (node.path, STATE)
    before = run.cells.get(cell)
    before = before and after_swap(before, cell, (), lambda: values[0], node, run)       # SWAP-64
    value, run.fresh[cell] = step(before, node, run, *values)
    return value


def state_operator(sig, what, check=None, choose=None):
    """An operator of the library with state: its signature, what its cell holds, in words, what the checker asks of a
    call besides, and where a call is lifted (call_with). What stands under it computes one activation (activated);
    its values are those of the positional arguments, then that of the named one, then env where it needs an interface."""
    HOLDING.append(sig.name)

    def operator(step):
        @scanner(sig.name)
        def scan_state(node, scope, owner, facts):
            facts.note('state-calls', (node, f'{sig.name} {what}'))
            scan_arguments(node, scope, owner, facts)

        @typer(sig.name)
        def type_state(node, t):
            result = call_with(sig, node, t, choose)
            if check is not None:
                check(node, t)
            return result

        @form(sig.name)
        def eval_state(node, env, run):
            n = 1 + len(sig.positional)                       # behind them the word of the named argument, where there is one, and its value
            given = [evaluate(e, env, run) for e in node.items[1:n] + node.items[n + 1:]]
            return activated(step, node, run, *given, *([env] if sig.where else []))
        return step
    return operator


def kept(value, node):
    """A value that a cell keeps for a later tick: no events, also where they stand behind a call and the checker does
    not see them (PREV-13; box signatures in 20-expressions)."""
    if isinstance(value, Events):
        not_modelled('signatures', f'{node.items[0].text} in Zeile {node.line} über Events')
    return value
```

Hinter einem Aufruf sagt der Typ, dass es Events sind, wie an einem `prev` ([[PREV-13]]):

```fuga finding=E-ZUSTAND-01@5
(defisland ohr :tick 60
  :out [(beat (Events Int))]
  (send 1 -> beat))
(let [f (fn [x] x)]
  (history (f (port ohr beat)) :depth 2))
```

```fuga finding=E-ZUSTAND-01@5
(defisland ohr :tick 60
  :out [(beat (Events Int))]
  (send 1 -> beat))
(let [f (fn [x] x)]
  (changed? (f (port ohr beat))))
```

Was `merge` ergibt, hat für den Prüfer des Modells jeden Typ ([[73-library]]); an einem Operator, der seinen Wert behält, hält das Modell dort im Lauf an (Kasten `signatures` in [[20-expressions]]):

```fuga clean open=signatures ticks=2
(defisland ohr :tick 60
  :out [(beat (Events Int))]
  (send 1 -> beat))
(history (merge (port ohr beat) (port ohr beat)) :depth 2)
```

```fuga clean open=signatures ticks=2
(defisland ohr :tick 60
  :out [(beat (Events Int))]
  (send 1 -> beat))
(changed? (merge (port ohr beat) (port ohr beat)))
```

Ebenso, wo eine Typvariable die Events verbirgt, auch hinter einem `do`:

```fuga clean open=signatures ticks=2
(defisland ohr :tick 60
  :out [(beat (Events Int))]
  (send 1 -> beat))
(defop neu [(x a)] -> Bool (changed? (do x)))
(neu (port ohr beat))
```

Ebenso hält es an einem Raster unter `changed?` und `debounce` an, das nur eine Typvariable nennt (Kasten `raster-signatures` in [[67-rasters]]):

```fuga clean open=raster-signatures size=2x1
(defop neu [(xs (List a))] -> Bool
  (match (first xs) ((Some x) (changed? x)) ((None) false)))
(neu [(generate (rel 1.0) (fn [p] 1.0))])
```

Was eine Liste anlegt oder über eine rechnet, ist nicht klein ([[INCR-07]]):

```python
LOOPS.extend(('added', 'removed', 'history', 'gather'))
OVER_COLLECTION.extend(('added', 'removed'))
HANDED.update({'added': ((0,),), 'removed': ((0,),)})     # the key of each comes from an element of the list (INCR-28)
```

```pycon
>>> report('(let [xs [1 2]] (count (added xs :key (fn [x] x))))')
L S S S  [1 2]
L L L L  (count (added xs :key (fn [x] x)))
L L L L  (added xs :key (fn [x] x))
```

Der `fn` hinter `:key` bekommt die Elemente der Liste, und mit ihnen kommt ihre Rate in seinen Körper ([[INCR-28]]):

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1,W-KOSTEN-02@3,W-KOSTEN-02@3 value=[],[]
(added [1 (round-int (seconds now))]
  :key (fn [x]
    (count [x])))
```

```fuga finding=W-KOSTEN-02@1,W-KOSTEN-02@1,W-KOSTEN-02@3,W-KOSTEN-02@3 value=[],[]
(removed [1 (round-int (seconds now))]
  :key (fn [x]
    (count [x])))
```

Zustand läuft mit seinem Kontext, auch wenn sich die Argumente nicht ändern ([[INCR-23]]).

## Was für alle gilt

![[STATE-01]]

![[STATE-02]]

![[STATE-03]]

![[STATE-40]]

![[NR-125]]

`smooth` und was in `Duration` zählt lesen `tick-dt`, ohne dass der Text es zeigt; der Prüfer nennt es unter den Eingängen des Ticks ([[ISLAND-35]]):

```pycon
>>> [tick_inputs(read(p)) for p in ('(time-true true)', '(smooth 1.0 0.1)', '(rising true)')]
[{'main': ('tick-dt',)}, {'main': ('tick-dt',)}, {'main': ()}]
```

```python
AT_TICK_DT.append(lambda facts: [node for node, what in facts.notes.get('state-calls', []) if node.items[0].text in TIMED + ['smooth']])
```

Derselbe Operator mit Zustand in mehreren Zweigen sind mehrere Instanzen, und `check` warnt ([[EACH-34]]). Die Warnung gibt das Modell für keinen Operator; wie bei einem `defop` ([[DEFOP-04]]) hält es an, wo einer der Operatoren dieses Kapitels an mehr als einer Stelle steht und eine davon in einem Zweig liegt (Kasten `instances` in [[52-defop]]). An `pulse-every` und `prev` hält es nicht an; dort fehlt die Warnung, wie bisher:

```fuga clean open=instances
(let [t (+ (prev t 0) 1)]
  (if (< t 3) (rising (= t 2)) (rising (= t 4))))
```

```fuga clean value=false,true,false,true
(let [t (+ (prev t 0) 1)
      a (rising (= t 2))
      b (rising (= t 4))]
  (if (< t 3) a b))
```

```python
def same_in_branches(facts):
    """Where the model stops: an operator of this chapter written at several places, one of them in a branch (EACH-34)."""
    calls = [node for node, what in facts.notes.get('state-calls', [])]
    for name in sorted({node.items[0].text for node in calls}):
        sites = [node for node in calls if node.items[0].text == name]
        if len(sites) > 1 and any(branch_between(facts.top[node.path[0]], node, facts, stairs=True) for node in sites):
            leave_open(facts, 'instances', f'{name} hat Zustand und steht an {len(sites)} Stellen, eine davon in einem Zweig')


AFTER.append(same_in_branches)
```

## Kanten

![[STATE-04]]

![[STATE-05]]

![[STATE-06]]

![[STATE-07]]

![[STATE-41]]

![[NR-121]]

![[STATE-08]]

![[STATE-09]]

![[STATE-10]]

### Elemente, die kommen und gehen

![[STATE-16]]

![[STATE-11]]

![[STATE-12]]

![[STATE-13]]

![[STATE-14]]

![[STATE-15]]

### Kanten von Hand

![[STATE-17]]

![[STATE-18]]

## Zeit in einem Kontext

![[STATE-19]]

![[STATE-20]]

![[STATE-21]]

![[STATE-22]]

![[STATE-23]]

### Eine Zeit mit eigenem Tempo

![[STATE-48]]

![[STATE-49]]

![[STATE-50]]

![[STATE-51]]

### Die Sekunden der Show

Zwei Hinweise sagen beim Schreiben, was erst nach Stunden oder Tagen auffällt.

![[STATE-52]]

![[STATE-53]]

![[STATE-54]]

Was mit jedem Tick um denselben Teil kleiner wird, verklingt in einer Island im Bildtakt auf einem schnellen Schirm schneller ([[LAG-21]]). Auch dazu sagt `check` etwas ([[ADR-0181]]):

![[STATE-55]]

![[STATE-56]]

![[STATE-57]]

![[STATE-58]]

## Glätten

![[STATE-24]]

![[STATE-25]]

![[STATE-26]]

![[STATE-27]]

![[STATE-28]]

## Verlauf und Takt

![[STATE-31]]

![[STATE-29]]

![[STATE-30]]

![[STATE-32]]

![[STATE-33]]

![[STATE-35]]

![[STATE-34]]

## Zahlen, die nicht endlich sind

Was eine Zelle von NaN und Unendlich annimmt, sagt [[98-finite]]; was ein Operator mit Zustand behält, folgt demselben Schutz.

![[STATE-43]]

![[STATE-44]]

![[STATE-45]]

![[STATE-46]]

![[STATE-47]]

![[STATE-42]]

## Kurven für die Zeit

![[STATE-39]]

![[STATE-36]]

![[STATE-37]]

![[STATE-38]]
