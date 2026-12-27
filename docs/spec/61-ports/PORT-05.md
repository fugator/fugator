---
type: rule
id: PORT-05
title: "Was ein Event-Port liest"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# PORT-05 Was ein Event-Port liest

> Ein Event-Port liest die Events, die diesem Tick zugestellt sind, in der Folge von ISLAND-08; ist ihm keines zugestellt, liest er keine.

Aus Z12 ([[ADR-0056]]), mit E2 („Events leben einen Tick, mit Position in der Tick-Ordnung“), E15 („Event-Ports wie in E2“) und [[ISLAND-03]].

`licht` aus F4 sendet in jedem Tick ein Event. `main` zählt in Tick 1 die Events der Ticks 0 und 1, in Tick 2 die der Ticks 2 und 3:

```fuga clean value=0,2,2
(defisland licht :tick 120 :out [(e (Events Int))]
  (let [k (+ (prev k -1) 1)] (send k -> e)))
(count (port licht e))
```

In der Folge von [[ISLAND-08]]: `fold` schreibt die Nummern der Ticks als Ziffern hintereinander, 0 und 1, dann 2 und 3, dann 4 und 5:

```fuga clean value=0,1,23,45
(defisland licht :tick 120 :out [(e (Events Int))]
  (let [k (+ (prev k -1) 1)] (send k -> e)))
(fold 0 (port licht e) (fn [s x] (+ (* s 10) x)))
```

Mit 30 Hz kommt nicht in jedem Tick von `main` ein Event an; dann liest er keines, nicht das vorige:

```fuga clean value=0,1,0,1,0
(defisland licht :tick 30 :out [(e (Events Int))]
  (let [k (+ (prev k -1) 1)] (send k -> e)))
(count (port licht e))
```

## Modell

Events sind im Modell eine Sammlung, aber keine Liste ([[48-for-each]]): die Werte in der Folge, in der der Tick sie liest. Ein `prev` über Events ist `E-ZUSTAND-01` ([[PREV-13]]). Sagt die Form des Ziels oder sein Typ, dass es Events sind (`has_events` in [[61-ports]]), meldet der Prüfer es, auch wo das `prev` nie rechnet. Kennt er den Typ nicht, wie den von `merge`, meldet er nichts. Für den Lauf schreibt er in dessen Typen, welche Zelle jedes `prev` liest: die des Namens, auf den es zurückblickt, sonst seine eigene ([[PREV-02]]). Trägt eine solche Zelle zu Beginn eines Ticks Events aus einem früheren, hält das Modell an (`CARRIED` in [[TICK-01]]), am Kasten `signatures` in [[20-expressions]], an dem es auch hält, wo der Prüfer die Sammlung eines `for-each` nicht sieht ([[EACH-32]]). Das gilt auch, wo das `prev` im Zweig eines `if` steht, der nicht läuft, denn die Zelle eines Namens schreibt das `let` in jedem Tick. Nur die eigene Zelle eines `prev` über einem Ausdruck ohne Namen schreibt allein dieses `prev`; steht es in einem Zweig, der nicht läuft, gibt das Modell einen Wert, wo der Satz einen Fehler verlangt. Das ist einer der bekannten Mängel im Kasten `signatures`. Was das Modell sonst mit Events tut, steht in [[61-ports]] unter „Lesen“.

Meist hält es schon vor dem Lauf an, wo der Befund an dem Typ hängt, den `merge` gibt ([[61-ports]]). Hinter einem Aufruf sieht es erst der Lauf:

```fuga clean open=signatures ticks=2
(defisland takt :tick 60 :out [(e (Events Int))] (send 1 -> e))
(let [f (fn [] (merge (port takt e)))
      es (f)]
  (count (prev es (f))))
```

```python
READ_BY_PREV = 'read by a prev'  # the run's types name each cell a prev reads, by its written place and name


def read_cell(p):
    """The cell a prev reads, as written: that of the name it looks back at, else its own (PREV-02)."""
    if p.target is not None and p.target.binding is not None:
        return p.target.binding.place, p.target.binding.name
    return p.place, None


@functools.lru_cache(maxsize=32)
def read_cells(trees):
    """For the run: each cell a prev reads (PREV-13)."""
    return {(READ_BY_PREV, read_cell(p)): True for p in gather(trees).notes.get('prevs', [])}


def carried_events(run):
    """At the start of a tick: a cell a prev reads holds events of an earlier tick (PREV-13), where the checker did not see them."""
    for (place, name), value in run.cells.items():
        if isinstance(value, Events) and run.types.get((READ_BY_PREV, (written(place), name))):
            not_modelled('signatures', f'ein prev liest die Events {show_value(value)} aus einem früheren Tick')


TYPED.append(read_cells)
CARRIED.append(carried_events)
```
