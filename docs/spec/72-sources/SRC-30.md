---
type: rule
id: SRC-30
title: "Die Maus zählt als Stift"
status: proposed
decisions:
  - "[[ADR-0156]]"
implementation: "keiner: Was `Pen` liefert, schreibt im Modell das Drehbuch eines Beispiels ([[ADR-0091]]), ohne zu sagen, ob es vom Stift oder von der Maus kommt; `(Committed s)` baut es erst mit den Typen von [[SRC-04]]"
---
# SRC-30 Die Maus zählt als Stift

> Was die Maus zeichnet, liefert ein Gerät der Art `Pen` wie einen Strich des Stifts, mit immer gleichem Druck.

Johannes' Antwort vom 24.12.2026 ([[ADR-0156]]). Die Stücke kommen wie die des Stifts ([[SRC-05]]) und zu ihrer Zeit ([[SRC-06]]); der `pressure` ist in jedem `PenSample` derselbe. Welcher Wert das ist, fragt [[NR-221]].

Ein Malprogramm nennt nur den Stift und zeichnet auch mit der Maus. Solange niemand zeichnet, kommt nichts an:

```fuga clean value=0,0,0
(use core input)
(Pen stift)
(count (port stift pen))
```

Ein Strich mit der Maus in zwei Stücken kommt an wie einer mit dem Stift. Von Hand gibt `welt` 0, 0, 1, 1, 2; das Modell hält an, bis es die Typen von [[SRC-04]] kennt:

```fuga clean open=library
(use core input)
(Pen stift)
(defisland welt :tick 120
  :in [(pen (Events PenEvent) :from stift)]
  (let [z (+ (prev z 0) (count pen))] z))
;; @ 1 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
;; @ 3 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
```

Einen Ausgang nur für die Maus hat `Pen` nicht ([[SRC-03]]):

```fuga error=E-PORT-03 line=2
(Pen stift)
(count (port stift maus))
```
