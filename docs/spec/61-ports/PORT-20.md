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

Ein `prev` liest auch dort seine Zelle:

```fuga clean value=0,5,5
(module haupt)
(use buehne)
(port welt n)
;; ---
(module buehne)
(defop cmd [] -> Int 1)
(defisland welt :tick 120 :in [(cmd Int :init 5)] :out [(n Int :init 0)]
  (send (prev cmd 9) -> n))
```

Wo ein Wort keinen Wert nennt, verdeckt er nichts: In einem Muster heißt der Fall wie zuvor ([[MATCH-01]], [[MATCH-05]]), und hinter `(List` steht ein Typ ([[COLL-05]]):

```fuga clean value=0,2,2
(module haupt)
(use buehne)
(port welt n)
;; ---
(module buehne)
(defenum E (A) (B Int))
(defisland welt :tick 120 :in [(A Int :init 5)] :out [(n Int :init 0)]
  (send (match (B 2) ((A) 1) ((B q) q)) -> n))
```

```fuga finding=E-MUSTER-03@8
(module haupt)
(use buehne)
(port welt n)
;; ---
(module buehne)
(defenum E (A) (B Int))
(defisland welt :tick 120 :in [(A Int :init 5)] :out [(n Int :init 0)]
  (send (match (B 2) (A 1)) -> n))
```

```fuga clean value=0,0
(module haupt)
(use buehne)
(port welt n)
;; ---
(module buehne)
(defrecord K (x Int))
(defisland welt :tick 120 :in [(K Int :init 5)] :out [(n Int :init 0)]
  (send (count (list (List K))) -> n))
```

Bindet der Körper den Namen noch einmal, gilt die innere Bindung:

```fuga clean value=0,3,3
(module haupt)
(use buehne)
(port welt n)
;; ---
(module buehne)
(defop cmd [] -> Int 1)
(defenum E (A) (B Int))
(defisland welt :tick 120 :in [(cmd Int :init 5)] :out [(n Int :init 0)]
  (send (match (B 2) ((A) cmd) ((B cmd) (+ cmd 1))) -> n))
```

Liest er von `show`, nennt sein Name auch das Control ([[PORT-41]]). Was ein anderes Modul so nennt, geht weder den Kopf noch den Körper etwas an:

```fuga clean value=0.0,0.5,0.5
(module haupt)
(use buehne)
(defop hell [] -> Float 1.0)
(port welt n)
;; ---
(module buehne)
(Control hell :default 0.5)
(defisland welt :tick 60 :in [(hell Float :from show)] :out [(n Float :init 0.0)]
  (send hell -> n))
```

Ein Control, das das Modul nicht sieht, bleibt `E-NAME-07` ([[MOD-13]]):

```fuga finding=E-NAME-07@7
(module haupt)
(use buehne)
(Control hell :default 0.5)
(port welt n)
;; ---
(module buehne)
(defisland welt :tick 60 :in [(hell Float :from show)] :out [(n Float :init 0.0)]
  (send hell -> n))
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

Für den Eingang steht der Name nur im Körper. Im Kopf meint er, was er außerhalb der Island meint, auch hinter dem `:init` eines anderen Eingangs, und ebenso in jedem Operator, den der Körper aufruft:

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

```fuga clean value=0.0,6.2831854820251465,6.2831854820251465
(defisland welt :tick 120 :in [(pi Float :init 1.0) (b Float :init (* 2.0 pi))] :out [(n Float :init 0.0)]
  (send b -> n))
(port welt n)
```

```fuga clean value=0,3,3
(defop a [] -> Int 3)
(defisland welt :tick 120 :in [(a Int :init 7) (b Int :init (a))] :out [(n Int :init 0)]
  (send b -> n))
(port welt n)
```

```fuga clean value=0.0,6.2831854820251465,6.2831854820251465
(defop g [] -> Float (* 2.0 pi))
(defisland welt :tick 120 :in [(pi Float :init 1.0)] :out [(n Float :init 0.0)]
  (send (g) -> n))
(port welt n)
```

```fuga clean value=0,4,4
(defop g [] -> Int (abs -4))
(defisland welt :tick 120 :in [(abs Int :init 1)] :out [(n Int :init 0)]
  (send (g) -> n))
(port welt n)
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
