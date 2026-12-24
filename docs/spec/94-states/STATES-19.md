---
type: rule
id: STATES-19
title: "Zurück"
status: decided
decisions:
  - "[[ADR-0145]]"
implementation: "`Tick.value` und `Tick.leads` in [[94-states]]"
---
# STATES-19 Zurück

> `(back-to m …)` führt zu dem letzten Zustand, auf den `m` passte, und dessen Zeit geht dort weiter, wo sie stand; gab es keinen oder gilt er schon, trifft die Zeile nicht zu.

S16 des Pakets ([[ADR-0145]], Karte 3). Eine Show macht Pause. Der Akt, der lief, kommt wieder, und seine vier Ticks zählen über die Pause hinweg: zwei davor (Tick 1 und 2), zwei danach:

```fuga clean value=1,2,2,9,9,9,2,2,3
(defenum Akt (Intro) (Malen))
(defenum Z (Aus) (Show Akt) (Pause))
(defenum T (Go) (Halt) (Weiter))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (Aus) :events (port pult op)
         ((Aus) (to (Show (Intro)) :on (Go)))
         ((Show (Intro)) (to (Show (Malen)) :after 0.0666))
         ((Show _) (to (Pause) :on (Halt)))
         ((Pause) (back-to (Show _) :on (Weiter))))
  ((Aus) 1) ((Show (Intro)) 2) ((Show (Malen)) 3) ((Pause) 9))
;; @ 1 pult op (Go)
;; @ 5 pult op (Halt)
;; @ 11 pult op (Weiter)
```

Galt noch keiner, trifft die Zeile nicht zu, und das Event ist verbraucht:

```fuga clean value=3,3,3,1
(defenum Z (A) (B) (C))
(defenum T (Tipp))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (C) :events (port pult op)
         ((C) (back-to (B) :on (Tipp)) (to (A) :after 0.05))
         ((A) (to (B) :on (Tipp))))
  ((A) 1) ((B) 2) ((C) 3))
;; @ 3 pult op (Tipp)
```

Gilt er schon, läuft seine Zeit weiter; die nächste Zeile, auf die das Event passt, kommt an die Reihe:

```fuga clean value=1,1,1,2
(defenum Z (A) (B))
(defenum T (Tipp))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op)
         (_ (back-to (A) :on (Tipp)))
         ((A) (to (B) :after 0.05)))
  ((A) 1) ((B) 2))
;; @ 3 pult op (Tipp)
```

```fuga clean value=1,1,3
(defenum Z (A) (B) (C))
(defenum T (Tipp))
(OscIn pult :port 8000 :out [(op (Events T) :at "/op")])
(match (states (A) :events (port pult op)
         (_ (back-to (A) :on (Tipp)) (to (C) :on (Tipp)))
         ((A) (to (B) :after 0.05)))
  ((A) 1) ((B) 2) ((C) 3))
;; @ 3 pult op (Tipp)
```

Jede Zeile merkt sich ihren eigenen. Ändert ein Swap das Muster, und passt es nicht mehr auf den, den sie hält, gab es für sie noch keinen:

```fuga clean value=1,2,3,3,1,2
(defenum Z (A) (B) (C))
(match (states (A)
         ((A) (to (B) :when true)) ((B) (to (C) :when true))
         ((C) (back-to (A) :after 0.0333)))
  ((A) 1) ((B) 2) ((C) 3))
```

```fuga clean value=1,2,3,3,3,3
(defenum Z (A) (B) (C) (D))
(match (states (A)
         ((A) (to (B) :when true)) ((B) (to (C) :when true))
         ((C) (back-to (A) :after 0.0333)) ((D) (to (D) :when true)))
  ((A) 1) ((B) 2) ((C) 3) ((D) 4))
;; === swap 3
(defenum Z (A) (B) (C) (D))
(match (states (A)
         ((A) (to (B) :when true)) ((B) (to (C) :when true))
         ((C) (back-to (D) :after 0.0333)) ((D) (to (D) :when true)))
  ((A) 1) ((B) 2) ((C) 3) ((D) 4))
```

## Modell

```python
CELL_TYPES[BACK] = lambda node, side: side.types[node.path[:-2]]    # the line lies in its group, the group in its states
```
