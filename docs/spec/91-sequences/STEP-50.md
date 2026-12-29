---
type: rule
id: STEP-50
title: "Ein fertiger Ablauf beim Swap"
status: decided
decisions:
  - "[[ADR-0134]]"
implementation: "`eval_sequence` und `go` in [[91-sequences]], `kept_by_sequences` in [[STEP-43]]"
---
# STEP-50 Ein fertiger Ablauf beim Swap

> Ein fertiger Ablauf geht nach einem Swap mit dem weiter, was in der neuen Fassung hinter dem Partner seines letzten Schritts kommt; hat dieser keinen oder endet er nicht, ist die Stelle ein Verlust.

Aus dem Bau des Pakets ([[ADR-0134]], Karte 8). Das Intro ist seit zwei Ticks fertig; wer live zwei Schritte darunter schreibt, bekommt sie, von dem Swap an gezählt:

```fuga clean effects=1->titel,-,-,0->titel,-,-,-,1->nebel,-
(sequence
  (send 1 -> titel) (wait 0.05) (send 0 -> titel))
;; === swap 5
(sequence
  (send 1 -> titel) (wait 0.05) (send 0 -> titel)
  (wait 0.0333) (send 1 -> nebel))
```

Ändert man an ihm etwas und hängt nichts an, geschieht nichts, auch nicht am letzten Schritt; seinen Partner findet er dann über die Stelle ([[STEP-34]], [[STEP-42]]):

```fuga clean value=5,5,5,5,6,6 effects=1->p,-,2->p,-,-,-
(do (sequence (send 1 -> p) (wait 0.0333) (send 2 -> p)) 5)
;; === swap 4
(do (sequence (send 1 -> p) (wait 0.0333) (send 9 -> p)) 6)
```

```fuga clean value=5,5,5,5,6,6 effects=1->p,-,2->p,-,-,-
(do (sequence (send 1 -> p) (wait 0.0333) (send 2 -> p)) 5)
;; === swap 4
(do (sequence (send 7 -> p) (wait 0.0333) (send 2 -> p)) 6)
```

Ändert man ihn und hängt etwas an, zählt nur, was dahinter steht:

```fuga clean effects=1->p,-,2->p,-,-,3->p
(sequence (send 1 -> p) (wait 0.0333) (send 2 -> p))
;; === swap 4
(sequence (send 1 -> p) (wait 0.0333) (send 9 -> p) (wait 0.0) (send 3 -> p))
```

Auch an einem `let` mit anderen Namen ist es dieselbe Form an derselben Stelle:

```fuga clean effects=-,1->p,-,3->p,-
(sequence (let [x 1] (wait 0.0) (send x -> p)))
;; === swap 3
(sequence (let [y 2] (wait 0.0) (send y -> p)) (send 3 -> p))
```

Steht der letzte Schritt in der neuen Fassung in einer Handlung mit einem Loch, geht es auch hinter ihm in ihr weiter; hier kommt in ihr nichts mehr ([[STEP-05]]):

```fuga clean effects=1->p;2->p,-,5->p,- unfinished=3
(sequence (send 1 -> p) (send 2 -> p))
;; === swap 2
(sequence (send 1 -> p) (if (< 1 2) (send 2 -> p) _) (send 5 -> p))
```

Kommt hinter ihm in ihr das Loch, bleibt der Ablauf davor, bis der Wert da ist, und nichts von dem, was dahinter in ihr steht, geschieht vorher ([[STEP-31]]):

```fuga clean effects=1->p,-,-,-,3->p;5->p,- unfinished=5
(let [n (+ (prev n 0) 1)]
  (sequence (send 1 -> p)))
;; === swap 2
(let [n (+ (prev n 0) 1)]
  (sequence (do (send 1 -> p) (send 3 -> p) (if (< n 5) _ (send 5 -> p)))))
```

Füllt ein zweiter Swap das Loch, geht es dort weiter:

```fuga clean effects=1->p,-,-,-,-,3->p,- unfinished=3
(sequence (send 1 -> p))
;; === swap 2
(sequence (do (send 1 -> p) _))
;; === swap 4
(sequence (do (send 1 -> p) (wait 0.0) (send 3 -> p)))
```

Der erste neue Schritt beginnt genau mit dem ersten Tick nach dem Swap:

```pycon
>>> trees = read('(sequence (send 1 -> p) (stay 5))')
>>> wert, cells, wirkungen = tick(trees, {((0,), PLACE): 0, ((0, 1), ENDED): 0})
>>> wert, wirkungen, cells[((0, 2), STANDS)]
(5, [], 0)
```

Das gilt auch, wenn der Swap den letzten Schritt in ein `together` setzt; das Warten dahinter beginnt mit dem Tick:

```fuga clean effects=1->p,-,-,-,-,2->p,-
(sequence (send 1 -> p))
;; === swap 2
(sequence (together (send 1 -> p)) (wait 0.05) (send 2 -> p))
```

```pycon
>>> trees = read('(sequence (together (send 1 -> p)) (stay 5))')
>>> wert, cells, wirkungen = tick(trees, {((0,), PLACE): 0, ((0, 1, 1), ENDED): 0})
>>> wert, wirkungen, cells[((0, 2), STANDS)]
(5, [], 0)
```

Der letzte Schritt darf auch nur ein Name sein:

```fuga clean effects=-,-,-,1->p,-
(let [x (nothing)] (sequence x))
;; === swap 3
(let [x (nothing)] (sequence x (send 1 -> p)))
```

Hinter dem letzten Schritt eines `repeat` kommt dessen erster. Legt der Swap eines um den fertigen Ablauf, beginnt die nächste Runde; mit `:times` war die alte die erste ([[STEP-44]]):

```fuga clean effects=1->p,-,-,-,-,1->p,-,1->p,-
(sequence (send 1 -> p) (wait 0.0333))
;; === swap 5
(sequence (repeat (send 1 -> p) (wait 0.0333)))
```

```fuga clean effects=1->p,-,-,-,-,1->p,-,2->p,-
(sequence (send 1 -> p) (wait 0.0333))
;; === swap 5
(sequence (repeat :times 2 (send 1 -> p) (wait 0.0333)) (send 2 -> p))
```

Ohne Partner braucht der Swap eine Bestätigung, und mit ihr beginnt der Ablauf von vorn ([[STEP-43]]):

```fuga clean effects=1->p,-,-,-,-
(sequence (send 1 -> p))
;; === swap 2
(sequence (wait 0.0) (send 2 -> p))
```

```fuga clean effects=1->p,-,-,2->p,-
(sequence (send 1 -> p))
;; === swap 2 confirm
(sequence (wait 0.0) (send 2 -> p))
```

Ebenso, wenn sein letzter Schritt nicht mehr endet, denn dahinter kommt der Ablauf nie:

```fuga clean effects=1->p,1->p,-,-,-,-
(sequence (repeat :times 2 (send 1 -> p) (wait 0.0)))
;; === swap 4
(sequence (repeat (send 1 -> p) (wait 0.0)))
```

```fuga clean effects=1->p,1->p,-,-,1->p,1->p
(sequence (repeat :times 2 (send 1 -> p) (wait 0.0)))
;; === swap 4 confirm
(sequence (repeat (send 1 -> p) (wait 0.0)))
```

Gibt der Ablauf nach dem Swap Werte, ist er nicht mehr fertig, denn ein solcher endet nie ([[STEP-20]]):

```fuga clean value=(),(),5,5 effects=1->p,-,-,-
(sequence (send 1 -> p))
;; === swap 2
(sequence (send 1 -> p) (stay 5))
```
