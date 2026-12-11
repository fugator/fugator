---
type: rule
id: PORT-20
title: "Ein Eingang liest wie port"
status: decided
decisions:
  - "[[ADR-0056]]"
---
# PORT-20 Ein Eingang liest wie port

> Ein Eingang im Kopf liest in jedem Tick, was `(port q n)` mit denselben Angaben liest, und sein Name steht im Körper dafür.

Aus P3 ([[ADR-0056]]), als Satz N28. Was die Angaben im Kopf bedeuten, sagte kein Satz; kern 7 Nr. 12 zählt, was im Kopf steht, zu den Eingängen des Ticks ([[ISLAND-34]]).

Die beiden Programme geben dieselben Werte; im ersten steht `:read :all` am Eingang, im zweiten an `port` (P3: `(zahl Float :from welt :read :all)` gibt im Körper unter `zahl` die Events, die `(port welt zahl :read :all)` gäbe):

```fuga clean value=0,0,2,2
(defisland a :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(defisland b :tick 60 :in [(n Int :from a :read :all)] :out [(m Int :init 0)]
  (send (count n) -> m))
(port b m)
```

```fuga clean value=0,0,2,2
(defisland a :tick 120 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(defisland b :tick 60 :out [(m Int :init 0)]
  (send (count (port a n :read :all)) -> m))
(port b m)
```

## Modell

```python
def read_entry(turn, e, env, run):
    """What an input reads in this tick: what (port q n) with the same options would read."""
    entry = output_of(turn.islands.heads, e.get(':from').text, e.name.text)
    every = events_of(port_kind(entry)) if is_events(entry) or all_read(e.options) else None
    offset = offset_of(turn.head, e.get(':offset')) if is_events(entry) else 0
    return read_port(turn, e.get(':from').text, e.name.text, every, offset,
                     lambda: of_port(entry, start_value(e.get(':init'), entry.get(':init'), env, run), 'Startwert'))
```
