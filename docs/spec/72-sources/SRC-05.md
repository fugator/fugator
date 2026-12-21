---
type: rule
id: SRC-05
title: "Pen liefert die Stücke eines Strichs"
status: decided
decisions:
  - "[[ADR-0090]]"
implementation: "keiner: Was `Pen` liefert, schreibt im Modell das Drehbuch eines Beispiels ([[ADR-0091]]); die Werte `(Committed s)` baut es erst mit den Typen von [[SRC-04]]"
---
# SRC-05 `Pen` liefert die Stücke eines Strichs

> Während der Stift zeichnet, liefert `Pen` jedes fest gewordene Stück eines Strichs als `(Committed s)`, alle Stücke eines Strichs mit derselben `StrokeId`.

Aus F2, Antwort B ([[ADR-0090]], Karte K2), als Satz N5. Was ein Stück ist und wann es fest wird, rechnet der Host (der Device-Actor mit `fit-curve`); im Modell schreibt das Drehbuch die Stücke. Ein Programm, das die Stücke eines Strichs zusammenfügen will, sucht sie nach ihrer `StrokeId`; wie ein Strich als einer wächst, sagt das Paket Zeichnen (`draw-strokes`).

Der Strich von SZ-16 bei 0:10 in fünf Stücken, 12 Ticks von `show` auseinander. `welt` zählt sie; das Modell hält an, bis es die Typen von [[SRC-04]] kennt. Von Hand: 0 bis Tick 1152, dann 1, 2, 3, 4 und ab Tick 1201 5.

```fuga clean open=library
(use core input)
(Pen stift)
(defisland welt :tick 120
  :in [(pen (Events PenEvent) :from stift)]
  (let [z (+ (prev z 0) (count pen))] z))
;; @ 1152 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
;; @ 1164 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
;; @ 1176 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
;; @ 1188 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
;; @ 1200 stift pen (Committed (PenStroke :id (StrokeId 1) :curve (curve (list PenSample)) :width 0.008))
```
