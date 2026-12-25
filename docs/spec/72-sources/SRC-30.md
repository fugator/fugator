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

Johannes' Antwort vom 24.12.2026 ([[ADR-0156]]). Die Stücke kommen wie die des Stifts ([[SRC-05]]) und zu ihrer Zeit ([[SRC-06]]); der `pressure` ist in jedem `PenSample` derselbe. Welcher Wert das ist, fragt [[NR-221]], und welches `Pen` den Strich bekommt, wenn eines ein `:device` nennt oder das Programm zwei hat, [[NR-222]].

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

Wer die Breite mit dem Druck wachsen lässt, bekommt mit der Maus überall dieselbe. Von Hand gibt der Strich unten, dessen Eckpunkte alle den Druck 0.5 haben, in Tick 1 `true`; das Modell hält ebenso an:

```fuga clean open=library
(use core input)
(let [druck [(PenSample :pos (vec2 0.1 0.1) :pressure 0.5 :tilt (vec2 0.0 0.0))
             (PenSample :pos (vec2 0.9 0.1) :pressure 0.5 :tilt (vec2 0.0 0.0))]]
  (all (for-each [s druck] (= s.pressure 0.5))))
```

Einen Ausgang nur für die Maus hat `Pen` nicht ([[SRC-03]]):

```fuga finding=E-PORT-03@2
(Pen stift)
(count (port stift maus))
```
