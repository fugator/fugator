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

Auch ohne `:offset` liest ein Eingang Events an eine Island im Sample-Takt wie `port`, eine Blocklänge später ([[ISLAND-33]]); das Programm gibt dieselben Werte wie das erste dort, in dem `klang` mit `port` liest:

```fuga clean value=-1,657,1457,2257
(defisland takt :tick 120 :out [(e (Events Int))] (send 1 -> e))
(defisland klang :tick 48000 :block 256 :in [(e (Events Int) :from takt)] :out [(m Int :init -1)]
  (let [s (+ (prev s -1) 1)]
    (if (< 0 (count e)) (send s -> m) (nothing))))
(port klang m)
```

Der Name eines Eingangs ist im Körper ein Name wie einer, den ein `let` bindet. Ein `prev` liest seine Zelle, und die gehört der Island, nicht dem Körper eines `reset-when` darin ([[PREV-02]], [[RESET-04]]). In Tick 0 von `b` gibt `(prev n -9)` den Startwert, in Tick 1 den Wert von `n` in Tick 0, die −1 aus dem `:init` von `a`, und in Tick 2 die 0, die `a` in Tick 0 gesendet hat, obwohl das `reset-when` in jedem Tick neu beginnt. `main` liest jeweils einen Tick später:

```fuga clean value=-5,-9,-1,0
(defisland a :tick 60 :out [(n Int :init -1)]
  (let [k (+ (prev k -1) 1)] (send k -> n)))
(defisland b :tick 60 :in [(n Int :from a)] :out [(m Int :init -5)]
  (reset-when true (send (prev n -9) -> m)))
(port b m)
```

Auch in einem Programm aus mehreren Modulen verdeckt er dort, was ein Modul so nennt, das eigene der Island oder ein anderes ([[LET-08]]):

```fuga clean value=1,6,6
(module haupt)
(use buehne)
(defop cmd [] -> Int 1)
(+ (port welt n) (cmd))
;; ---
(module buehne)
(defisland welt :tick 120 :in [(cmd Int :init 5)] :out [(n Int :init 0)]
  (send cmd -> n))
```

```fuga clean value=0,5,5
(module haupt)
(use buehne)
(port welt n)
;; ---
(module buehne)
(defop cmd [] -> Int 1)
(defisland welt :tick 120 :in [(cmd Int :init 5)] :out [(n Int :init 0)]
  (send cmd -> n))
```

```fuga clean value=1,6,6
(module haupt)
(use buehne)
(defop cmd [] -> Int 1)
(+ (port welt n) (cmd))
;; ---
(module buehne)
(defrecord K (x Int))
(defisland welt :tick 120 :in [(cmd K :init (K :x 5))] :out [(n Int :init 0)]
  (send cmd.x -> n))
```

Der Name eines Ausgangs steht im Körper nur hinter `->` für den Ausgang ([[PORT-13]]); sonst meint er dort, was das Modul so nennt:

```fuga clean value=0,1,1
(module haupt)
(use buehne)
(port welt n)
;; ---
(module buehne)
(defop n [] -> Int 1)
(defisland welt :tick 120 :out [(n Int :init 0)]
  (send (n) -> n))
```

Im Kopf steht der Name noch nicht für den Eingang:

```fuga clean value=0,1,1
(module haupt)
(use buehne)
(port welt n)
;; ---
(module buehne)
(defop cmd [] -> Int 1)
(defisland welt :tick 120 :in [(cmd Int :init (cmd))] :out [(n Int :init 0)]
  (send cmd -> n))
```

Darum heißt ein Eingang auch nicht wie eine Kernform ([[LET-10]]):

```fuga finding=E-NAME-04@2
(defisland a :tick 60 :out [(if Int :init 0)] (send 1 -> if))
(defisland b :tick 60 :in [(if Int :from a)] :out [(m Int :init 0)] (send 1 -> m))
(port b m)
```

## Modell

```python
def read_entry(turn, e, env, run):
    """What an input reads in this tick: what (port q n) with the same options would read; without :from what the
    show sends to it, with :from a trigger its events (input_source in 61-ports)."""
    sender, port, entry = input_source(turn.islands.heads, turn.name, e)
    if sender == 'show' and port in control_names(turn.islands):
        return read_control(turn, port, e.get(':init'), env, run, e.node)
    every = events_of(port_kind(entry)) if is_events(entry) or all_read(e.options) else None
    return read_port(turn, sender, port, every, written_offset(e.get(':offset')) if is_events(entry) else None,
                     lambda: of_port(entry, start_value(e.get(':init'), entry.get(':init'), env, run), 'Startwert', carried_from(sender, turn.islands)), e.node)
```
