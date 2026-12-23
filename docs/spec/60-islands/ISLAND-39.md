---
type: rule
id: ISLAND-39
title: "Der Aufruf eines Operators, der Zustand aus Nachrichten von außen rechnet"
status: decided
decisions:
  - "[[ADR-0106]]"
implementation: "`outside_state` in [[61-ports]]"
---
# ISLAND-39 Der Aufruf eines Operators, der Zustand aus Nachrichten von außen rechnet

> Der Aufruf eines Operators rechnet Zustand aus Nachrichten von außen, wenn ein Ausdruck in dessen Körper es tut.

Aus N4 ([[ADR-0106]], ohne Karte). Den Körper eines Operators rechnet das Modell dort, wo er aufgerufen wird; als Definition gehört er nicht zu den Ausdrücken, die `main` bilden ([[TICK-03]]). Steht das Lesen im Körper auf oberster Ebene, bekommt darum der Aufruf den Hinweis ([[ISLAND-37]]), hier in Zeile 3 und nicht in Zeile 2:

```fuga finding=W-HINWEIS-20@3 value=0,0,0,0
(Pen stift)
(defop striche [] -> Int (let [s (+ (prev s 0) (count (port stift pen)))] s))
(striche)
```

Steht das Lesen dort in einem Zweig, bekommt es auch der Körper. Aus einer Island auf dem Raster aufgerufen, steht der Hinweis dann nur im Körper, in Zeile 4:

```fuga finding=W-HINWEIS-20@4 value=0,0,0,0
(Pen stift)
(defop striche [(an Bool)] -> Int
  (let [s (if an
              (+ (prev s 0) (count (port stift pen)))
              0)]
    s))
(defisland welt :tick 120 :out [(summe Int :init 0)]
  (send (striche true) -> summe))
(port welt summe)
```
