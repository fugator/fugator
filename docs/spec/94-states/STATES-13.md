---
type: rule
id: STATES-13
title: "Events, die warten"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`Tick.goes_on` in [[94-states]]; beim Swap `events_wait_on`"
---
# STATES-13 Events, die warten

> Events, die hinter dem stehen, das den Zustand gewechselt hat, warten auf den nächsten Tick und stehen dort vor den neuen.

S11 des Pakets ([[ADR-0145]], Karte 2). Drei Tipps in Tick 1, und jeder wirkt:

```fuga clean value=1,2,3,1,1
(defenum Z (A) (B) (C))
(defenum T (Tipp))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op)
         ((A) (to (B) :on (Tipp))) ((B) (to (C) :on (Tipp))) ((C) (to (A) :on (Tipp))))
  ((A) 1) ((B) 2) ((C) 3))
;; @ 1 pult op (Tipp)
;; @ 1 pult op (Tipp)
;; @ 1 pult op (Tipp)
```

In Tick 2 kommt `(Halt)` hinzu und steht hinter dem `(Go)`, das wartet:

```fuga clean value=1,2,3,3
(defenum Z (A) (B) (C))
(defenum T (Go) (Halt))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op)
         ((A) (to (B) :on (Go))) ((B) (to (C) :on (Go)) (to (A) :on (Halt))))
  ((A) 1) ((B) 2) ((C) 3))
;; @ 1 pult op (Go)
;; @ 1 pult op (Go)
;; @ 3 pult op (Halt)
```

Wechselt ihn eine Zeile ohne `:on`, wartet nichts: Dann stand vor ihr kein Event, das ihn gewechselt hätte, und alle sind verbraucht ([[STATES-14]]).

```fuga clean value=1,2,2,2
(defenum Z (A) (B) (C))
(defenum T (Go))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op) ((A) (to (B) :when true)) ((B) (to (C) :on (Go))))
  ((A) 1) ((B) 2) ((C) 3))
;; @ 1 pult op (Go)
```

Das ist eine Ausnahme davon, dass Events einen Tick leben (R7; [[PREV-13]]). Was wartet, gehört zum Zustand des `states`, und ein Swap übernimmt es mit ihm. Hier wartet beim Swap ein Tipp:

```fuga clean value=1,1,2,3,3
(defenum Z (A) (B) (C))
(defenum T (Tipp))
(defisland pult :tick 60 :out [(op (Events T))]
  (let [n (+ (prev n -1) 1)] (when (= n 1) (do (send (Tipp) -> op) (send (Tipp) -> op)))))
(match (states (A) :events (port pult op) ((A) (to (B) :on (Tipp))) ((B) (to (C) :on (Tipp))))
  ((A) 1) ((B) 2) ((C) 3))
;; === swap 3
(defenum Z (A) (B) (C))
(defenum T (Tipp))
(defisland pult :tick 60 :out [(op (Events T))]
  (let [n (+ (prev n -1) 1)] (when (= n 1) (do (send (Tipp) -> op) (send (Tipp) -> op)))))
(match (states (A) :events (port pult op) ((A) (to (B) :on (Tipp))) ((B) (to (C) :on (Tipp))) ((C) (to (A) :when false)))
  ((A) 1) ((B) 2) ((C) 3))
```

Liest die neue Fassung keine Events mehr, gehen sie verloren, und der Swap braucht eine Bestätigung ([[SWAP-12]]):

```fuga clean value=1,1,2,3,3
(defenum Z (A) (B) (C))
(defenum T (Tipp))
(defisland pult :tick 60 :out [(op (Events T))]
  (let [n (+ (prev n -1) 1)] (when (= n 1) (do (send (Tipp) -> op) (send (Tipp) -> op)))))
(match (states (A) :events (port pult op) ((A) (to (B) :on (Tipp))) ((B) (to (C) :on (Tipp))))
  ((A) 1) ((B) 2) ((C) 3))
;; === swap 3
(defenum Z (A) (B) (C))
(defenum T (Tipp))
(defisland pult :tick 60 :out [(op (Events T))]
  (let [n (+ (prev n -1) 1)] (when (= n 1) (do (send (Tipp) -> op) (send (Tipp) -> op)))))
(match (states (A) ((A) (to (B) :when false) (to (C) :when false)))
  ((A) 1) ((B) 2) ((C) 3))
```

Haben die neuen Events oder die Zustände einen anderen Typ, entscheidet das E17, und das Modell hält an ([[SWAP-11]], Kasten `shapes` in [[69-swap]]):

```fuga clean open=shapes ticks=5
(defenum Z (A) (B))
(defenum T (Tipp))
(defenum U (Tapp))
(defisland pult :tick 60 :out [(op (Events T)) (oq (Events U))]
  (let [n (+ (prev n -1) 1)] (when (= n 1) (do (send (Tipp) -> op) (send (Tipp) -> op)))))
(states (A) :events (port pult op) ((A) (to (B) :on (Tipp))) ((B) (to (A) :on (Tipp))))
;; === swap 3
(defenum Z (A) (B))
(defenum T (Tipp))
(defenum U (Tapp))
(defisland pult :tick 60 :out [(op (Events T)) (oq (Events U))]
  (let [n (+ (prev n -1) 1)] (when (= n 1) (do (send (Tipp) -> op) (send (Tipp) -> op)))))
(states (A) :events (port pult oq) ((A) (to (B) :on (Tapp))) ((B) (to (A) :on (Tapp))))
```

```fuga clean open=shapes ticks=4
(defenum Z (A) (B))
(defenum Y (C) (D))
(let [z (states (A) ((A) (to (B) :when true)))] 1)
;; === swap 2
(defenum Z (A) (B))
(defenum Y (C) (D))
(let [z (states (C) ((C) (to (D) :when true)))] 1)
```

## Modell

```python
CELL_TYPES[IN_STATE] = lambda node, side: side.types[node.path]
WAITING_EVENTS = '(waiting)'    # what a states of A holds beside its state while events wait, for the swap


def type_of_events(node, side):
    events = states_parts(node)[1]
    return None if events is None else side.types[events.path]


CELL_TYPES[WAITING_EVENTS] = type_of_events


def events_wait_on(there, p, state, cells):
    """Events that wait go on in a states with events of their type; in one without :events they are lost."""
    for cell in [c for c in there if c[1] == IN_STATE and there[c] and state[c].waiting]:
        waiting, now = (cell[0], WAITING_EVENTS), (there[cell][0], WAITING_EVENTS)
        if type_of_events(p.b.nodes[site(now)], p.b) is None:
            there[waiting] = None
        else:
            type_stays(p, waiting, now)


UNDONE.append(events_wait_on)
```
